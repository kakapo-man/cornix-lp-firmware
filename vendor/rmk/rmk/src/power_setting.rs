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

use core::sync::atomic::{AtomicU8, Ordering};

use crate::SPLIT_CENTRAL_SLEEP_TIMEOUT_SECONDS;
use crate::event::{PowerSettingChangedEvent, PowerSettingKind, publish_event};

/// Split-link sleep timeout choices in seconds: 30 min, 60 min, 120 min, never.
/// `0` disables the idle timeout (the link still sleeps while the host is
/// suspended).
pub const SPLIT_SLEEP_CHOICES_SECS: [u32; 4] = [30 * 60, 60 * 60, 120 * 60, 0];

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

/// Restore the saved choices. Called once at boot, before the split link starts.
#[cfg(feature = "storage")]
pub(crate) async fn load_from_storage() {
    if let Some(index) = crate::storage::read_power_setting(PowerSettingKind::SplitSleep).await
        && (index as usize) < SPLIT_SLEEP_CHOICES_SECS.len()
    {
        SPLIT_SLEEP_INDEX.store(index, Ordering::Release);
    }
    info!("Split sleep timeout: {}s", split_sleep_timeout_secs());
}
