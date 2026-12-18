//! Power settings the user can change at runtime with a dedicated key.
//!
//! Each setting is a small list of choices. Pressing its key moves to the next
//! choice (wrapping around), saves the choice to flash so it survives a power
//! cycle, and publishes a [`PowerSettingChangedEvent`] so an indicator can show
//! which choice is now active.
//!
//! Settings:
//! - split-link sleep timeout: how long without key input before the central
//!   slows the left<->right link to save power (see `split::ble::central`).
//! - transmit power: radio power of each connection, on both halves. The
//!   central forwards a change to the peripheral over the split link, and the
//!   peripheral saves and applies it too.
//! - deep sleep timeout: how long without key input before a half powers off
//!   (system off) until a key wakes it. Kept on both halves like the transmit
//!   power; the firmware's deep sleep processor does the timing and power-off.

use core::sync::atomic::{AtomicU8, AtomicU16, Ordering};

use crate::SPLIT_CENTRAL_SLEEP_TIMEOUT_SECONDS;
use crate::event::{PowerSettingChangedEvent, PowerSettingKind, publish_event};

/// Split-link sleep timeout choices in seconds: never, 60 min, 120 min.
/// `0` disables the idle timeout (the link still sleeps while the host is
/// suspended).
pub const SPLIT_SLEEP_CHOICES_SECS: [u32; 3] = [0, 60 * 60, 120 * 60];

/// Start from `split_central_sleep_timeout_seconds` in keyboard.toml when it is
/// one of the choices, otherwise from 60 min.
const fn default_split_sleep_index() -> u8 {
    let mut i = 0;
    while i < SPLIT_SLEEP_CHOICES_SECS.len() {
        if SPLIT_SLEEP_CHOICES_SECS[i] == SPLIT_CENTRAL_SLEEP_TIMEOUT_SECONDS {
            return i as u8;
        }
        i += 1;
    }
    1
}

static SPLIT_SLEEP_INDEX: AtomicU8 = AtomicU8::new(default_split_sleep_index());

/// Current split-link sleep timeout in seconds; `0` means never.
pub(crate) fn split_sleep_timeout_secs() -> u32 {
    let index = SPLIT_SLEEP_INDEX.load(Ordering::Acquire) as usize;
    SPLIT_SLEEP_CHOICES_SECS[index.min(SPLIT_SLEEP_CHOICES_SECS.len() - 1)]
}

/// Move to the next split-link sleep timeout, save it and restart the idle
/// timer so the new value applies right away.
pub(crate) async fn cycle_split_sleep() {
    let next = (SPLIT_SLEEP_INDEX.load(Ordering::Acquire) + 1) % SPLIT_SLEEP_CHOICES_SECS.len() as u8;
    SPLIT_SLEEP_INDEX.store(next, Ordering::Release);
    info!("Split sleep timeout: {}s", split_sleep_timeout_secs());

    #[cfg(feature = "storage")]
    crate::storage::write_power_setting(PowerSettingKind::SplitSleep, next).await;

    // `false` = activity: the sleep manager restarts its wait with the new value.
    crate::split::ble::central::update_activity_time();
    publish_event(PowerSettingChangedEvent {
        kind: PowerSettingKind::SplitSleep,
        index: next,
    });
}

/// Deep sleep timeout choices in seconds: never, 2 h, 4 h.
pub const DEEP_SLEEP_CHOICES_SECS: [u32; 3] = [0, 2 * 60 * 60, 4 * 60 * 60];

/// Starts at 2 h.
static DEEP_SLEEP_INDEX: AtomicU8 = AtomicU8::new(1);

/// Key input (or a setting change) on this half; restarts the deep sleep timer.
static ACTIVITY: embassy_sync::signal::Signal<crate::RawMutex, ()> = embassy_sync::signal::Signal::new();

/// Current deep sleep timeout in seconds; `0` means never.
pub fn deep_sleep_timeout_secs() -> u32 {
    let index = DEEP_SLEEP_INDEX.load(Ordering::Acquire) as usize;
    DEEP_SLEEP_CHOICES_SECS[index.min(DEEP_SLEEP_CHOICES_SECS.len() - 1)]
}

pub(crate) fn deep_sleep_index() -> u8 {
    DEEP_SLEEP_INDEX.load(Ordering::Acquire)
}

/// Note key input on this half (central: any key of either half; peripheral:
/// its own keys).
pub(crate) fn note_activity() {
    ACTIVITY.signal(());
}

/// Wait for key input on this half, or for a deep sleep setting change.
pub async fn wait_activity() {
    ACTIVITY.wait().await
}

/// Move to the next deep sleep timeout (central key). Forwarded to the
/// peripheral like the transmit power.
pub(crate) async fn cycle_deep_sleep() {
    let next = (deep_sleep_index() + 1) % DEEP_SLEEP_CHOICES_SECS.len() as u8;
    set_deep_sleep_index(next).await;
}

/// Use, save and announce a deep sleep timeout. On the peripheral this is
/// called with the value forwarded by the central.
pub(crate) async fn set_deep_sleep_index(index: u8) {
    if index as usize >= DEEP_SLEEP_CHOICES_SECS.len() {
        return;
    }
    DEEP_SLEEP_INDEX.store(index, Ordering::Release);
    info!("Deep sleep timeout: {}s", deep_sleep_timeout_secs());

    #[cfg(feature = "storage")]
    crate::storage::write_power_setting(PowerSettingKind::DeepSleep, index).await;

    // Restart the deep sleep timer with the new value.
    note_activity();
    publish_event(PowerSettingChangedEvent {
        kind: PowerSettingKind::DeepSleep,
        index,
    });
}

/// Index of a setting the central keeps in step with the peripheral.
pub(crate) fn synced_index(kind: PowerSettingKind) -> u8 {
    match kind {
        PowerSettingKind::TxPower => tx_power_index(),
        PowerSettingKind::DeepSleep => deep_sleep_index(),
        PowerSettingKind::SplitSleep => SPLIT_SLEEP_INDEX.load(Ordering::Acquire),
    }
}

/// Apply a setting forwarded by the central (peripheral side). Only a new
/// value is saved and applied.
pub(crate) async fn apply_synced(kind: PowerSettingKind, index: u8) {
    if index == synced_index(kind) {
        return;
    }
    match kind {
        PowerSettingKind::TxPower => set_tx_power_index(index).await,
        PowerSettingKind::DeepSleep => set_deep_sleep_index(index).await,
        // Only the central slows the split link; nothing to do here.
        PowerSettingKind::SplitSleep => {}
    }
}

/// Transmit power choices in dBm. The nRF52840 tops out at +8 dBm.
pub const TX_POWER_CHOICES_DBM: [i8; 5] = [0, 2, 4, 6, 8];

/// Starts at +8 dBm, the `default_tx_power` in keyboard.toml. That value is
/// also what advertising (searching for the PC or the other half) keeps using:
/// only established connections follow this setting.
static TX_POWER_INDEX: AtomicU8 = AtomicU8::new(TX_POWER_CHOICES_DBM.len() as u8 - 1);

/// Connection handles whose transmit power follows the setting: the PC link
/// (central only) and the split link. `NO_CONN` when not known yet.
const NO_CONN: u16 = u16::MAX;
static HOST_CONN: AtomicU16 = AtomicU16::new(NO_CONN);
static SPLIT_CONN: AtomicU16 = AtomicU16::new(NO_CONN);

/// Which link a connection handle belongs to.
pub(crate) enum Link {
    Host,
    Split,
}

/// Index of the current transmit power in [`TX_POWER_CHOICES_DBM`].
pub(crate) fn tx_power_index() -> u8 {
    TX_POWER_INDEX.load(Ordering::Acquire)
}

fn tx_power_dbm() -> i8 {
    TX_POWER_CHOICES_DBM[(tx_power_index() as usize).min(TX_POWER_CHOICES_DBM.len() - 1)]
}

/// A connection came up: remember its handle and give it the current power.
/// A stale handle from an earlier connection is simply overwritten.
pub(crate) fn tx_power_connected(link: Link, handle: u16) {
    match link {
        Link::Host => HOST_CONN.store(handle, Ordering::Release),
        Link::Split => SPLIT_CONN.store(handle, Ordering::Release),
    }
    apply_tx_power(handle);
}

/// Move to the next transmit power (central key). The split driver forwards
/// the change to the peripheral when it sees the published event.
pub(crate) async fn cycle_tx_power() {
    let next = (tx_power_index() + 1) % TX_POWER_CHOICES_DBM.len() as u8;
    set_tx_power_index(next).await;
}

/// Use, save and announce a transmit power. On the peripheral this is called
/// with the value forwarded by the central.
pub(crate) async fn set_tx_power_index(index: u8) {
    if index as usize >= TX_POWER_CHOICES_DBM.len() {
        return;
    }
    TX_POWER_INDEX.store(index, Ordering::Release);
    info!("TX power: {} dBm", tx_power_dbm());

    #[cfg(feature = "storage")]
    crate::storage::write_power_setting(PowerSettingKind::TxPower, index).await;

    for handle in [HOST_CONN.load(Ordering::Acquire), SPLIT_CONN.load(Ordering::Acquire)] {
        if handle != NO_CONN {
            apply_tx_power(handle);
        }
    }
    publish_event(PowerSettingChangedEvent {
        kind: PowerSettingKind::TxPower,
        index,
    });
}

/// Set the transmit power of one connection with Nordic's vendor HCI command
/// (Zephyr Write Tx Power Level). The default power set at start-up can not be
/// changed once the controller runs, but each connection's power can.
///
/// The command is called directly, like nrf-sdc itself does for every HCI
/// command: it is synchronous and runs on the same executor as the BLE host,
/// so it never overlaps another controller call. The C function comes from the
/// SoftDevice Controller library already linked into the firmware; the two
/// structs mirror its packed C layout.
#[cfg(feature = "_nrf_ble")]
fn apply_tx_power(handle: u16) {
    #[repr(C, packed)]
    struct Params {
        handle_type: u8,
        handle: u16,
        tx_power_level: i8,
    }
    #[repr(C, packed)]
    struct Return {
        handle_type: u8,
        handle: u16,
        selected_tx_power: i8,
    }
    unsafe extern "C" {
        fn sdc_hci_cmd_vs_zephyr_write_tx_power(params: *const Params, ret: *mut Return) -> u8;
    }
    // SDC_HCI_VS_TX_POWER_HANDLE_TYPE_CONN
    const HANDLE_TYPE_CONN: u8 = 0x02;

    let params = Params {
        handle_type: HANDLE_TYPE_CONN,
        handle,
        tx_power_level: tx_power_dbm(),
    };
    let mut ret = Return {
        handle_type: 0,
        handle: 0,
        selected_tx_power: 0,
    };
    let status = unsafe { sdc_hci_cmd_vs_zephyr_write_tx_power(&params, &mut ret) };
    if status == 0 {
        let selected = ret.selected_tx_power;
        info!("TX power of connection {}: {} dBm", handle, selected);
    } else {
        // For example a handle whose connection has already closed.
        warn!("Setting TX power of connection {} failed: {}", handle, status);
    }
}

#[cfg(not(feature = "_nrf_ble"))]
fn apply_tx_power(_handle: u16) {}

/// Restore the saved choices. Called once at boot on each half, before its
/// links start.
#[cfg(feature = "storage")]
pub(crate) async fn load_from_storage() {
    if let Some(index) = crate::storage::read_power_setting(PowerSettingKind::SplitSleep).await
        && (index as usize) < SPLIT_SLEEP_CHOICES_SECS.len()
    {
        SPLIT_SLEEP_INDEX.store(index, Ordering::Release);
    }
    if let Some(index) = crate::storage::read_power_setting(PowerSettingKind::TxPower).await
        && (index as usize) < TX_POWER_CHOICES_DBM.len()
    {
        TX_POWER_INDEX.store(index, Ordering::Release);
    }
    if let Some(index) = crate::storage::read_power_setting(PowerSettingKind::DeepSleep).await
        && (index as usize) < DEEP_SLEEP_CHOICES_SECS.len()
    {
        DEEP_SLEEP_INDEX.store(index, Ordering::Release);
    }
    info!(
        "Split sleep timeout: {}s, TX power: {} dBm, deep sleep timeout: {}s",
        split_sleep_timeout_secs(),
        tx_power_dbm(),
        deep_sleep_timeout_secs()
    );
}
