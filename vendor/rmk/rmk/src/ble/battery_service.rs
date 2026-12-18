use core::sync::atomic::Ordering;

use embassy_futures::join::join;
use embassy_futures::select::{Either, select};
use embassy_sync::pubsub::Subscriber;
use embassy_time::{Duration, Instant, Timer, with_timeout};
use rmk_types::battery::BatteryStatus;
use trouble_host::prelude::*;

use super::ble_server::Server;
use crate::ble::SLEEPING_STATE;
use crate::core_traits::Runnable;
use crate::event::{BatteryStatusEvent, SubscribableEvent};
use crate::keyboard::LAST_KEY_TIMESTAMP;

/// Battery service
#[gatt_service(uuid = service::BATTERY)]
pub(crate) struct BatteryService {
    /// Battery Level
    #[descriptor(uuid = descriptors::VALID_RANGE, read, value = [0, 100])]
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read, notify)]
    pub(crate) level: u8,
}

/// Second battery service: the battery level of the split peripheral (right half).
///
/// Hosts that understand several battery services (e.g. Linux) show it as a
/// separate battery; the user description tells which half it is.
#[cfg(feature = "split")]
#[gatt_service(uuid = service::BATTERY)]
pub(crate) struct PeripheralBatteryService {
    /// Battery Level of the peripheral
    #[descriptor(uuid = descriptors::VALID_RANGE, read, value = [0, 100])]
    #[descriptor(uuid = descriptors::CHARACTERISTIC_USER_DESCRIPTION, read, value = "Right")]
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read, notify)]
    pub(crate) level: u8,
}

/// Latest battery level received from the peripheral, `NO_LEVEL` until the first report.
#[cfg(feature = "split")]
static PERIPHERAL_BATTERY_LEVEL: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(NO_LEVEL);
#[cfg(feature = "split")]
const NO_LEVEL: u8 = u8::MAX;
/// Signaled when `PERIPHERAL_BATTERY_LEVEL` changes.
#[cfg(feature = "split")]
static PERIPHERAL_BATTERY_CHANGED: embassy_sync::signal::Signal<crate::RawMutex, ()> =
    embassy_sync::signal::Signal::new();

/// The peripheral's last reported battery level, if any.
#[cfg(feature = "split")]
pub(crate) fn peripheral_battery_level() -> Option<u8> {
    match PERIPHERAL_BATTERY_LEVEL.load(Ordering::Acquire) {
        NO_LEVEL => None,
        level => Some(level),
    }
}

/// Remember the peripheral's battery level; the host is notified only when it changes.
#[cfg(feature = "split")]
pub(crate) fn set_peripheral_battery_level(level: u8) {
    if PERIPHERAL_BATTERY_LEVEL.swap(level, Ordering::AcqRel) != level {
        PERIPHERAL_BATTERY_CHANGED.signal(());
    }
}

pub(crate) struct BleBatteryServer<'stack, 'server, 'conn, P: PacketPool> {
    battery_level: Characteristic<u8>,
    #[cfg(feature = "split")]
    peripheral_battery_level: Characteristic<u8>,
    conn: &'conn GattConnection<'stack, 'server, P>,
    sub: Subscriber<
        'static,
        crate::RawMutex,
        BatteryStatusEvent,
        { crate::BATTERY_STATUS_EVENT_CHANNEL_SIZE },
        { crate::BATTERY_STATUS_EVENT_SUB_SIZE },
        { crate::BATTERY_STATUS_EVENT_PUB_SIZE },
    >,
}

impl<'stack, 'server, 'conn, P: PacketPool> BleBatteryServer<'stack, 'server, 'conn, P> {
    pub(crate) fn new(server: &Server, conn: &'conn GattConnection<'stack, 'server, P>) -> Self {
        Self {
            battery_level: server.battery_service.level,
            #[cfg(feature = "split")]
            peripheral_battery_level: server.peripheral_battery_service.level,
            conn,
            sub: BatteryStatusEvent::subscriber(),
        }
    }
}

impl<P: PacketPool> Runnable for BleBatteryServer<'_, '_, '_, P> {
    async fn run(&mut self) -> ! {
        // Wait 2 seconds, ensure that gatt server has been started
        Timer::after_secs(2).await;

        #[cfg(feature = "split")]
        {
            let peripheral = Self::report_peripheral(self.peripheral_battery_level, self.conn);
            let central = self.report_central();
            match select(central, peripheral).await {
                Either::First(never) | Either::Second(never) => never,
            }
        }
        #[cfg(not(feature = "split"))]
        self.report_central().await
    }
}

impl<'stack, 'server, 'conn, P: PacketPool> BleBatteryServer<'stack, 'server, 'conn, P> {
    /// Report the peripheral's battery level: once after connecting (if known),
    /// then only when the level changes. The peripheral already sends its level
    /// to the central, so this adds no radio work on the peripheral side.
    #[cfg(feature = "split")]
    async fn report_peripheral(
        characteristic: Characteristic<u8>,
        conn: &'conn GattConnection<'stack, 'server, P>,
    ) -> ! {
        let mut last_sent = NO_LEVEL;
        loop {
            let level = PERIPHERAL_BATTERY_LEVEL.load(Ordering::Acquire);
            if level != NO_LEVEL && level != last_sent {
                match characteristic.notify(conn, &level, true).await {
                    Ok(()) => last_sent = level,
                    Err(e) => error!("Failed to notify peripheral battery level: {:?}", e),
                }
            }
            PERIPHERAL_BATTERY_CHANGED.wait().await;
        }
    }

    async fn report_central(&mut self) -> ! {

        // First report after connected.
        //
        // Prefer the cached status from the processor — that way a host that
        // connects after the level has already stabilized (battery clamped at
        // 100%, no recent key activity, etc.) doesn't have to wait for a state
        // change to learn the level. If the cache is empty, fall through to
        // waiting on the event stream.
        let first_report = async {
            if let BatteryStatus::Available { level: Some(level), .. } =
                crate::input_device::battery::current_battery_status()
                && self.battery_level.notify(self.conn, &level, true).await.is_ok()
            {
                return;
            }
            loop {
                if let BatteryStatus::Available { level: Some(level), .. } = self.sub.next_message_pure().await.0 {
                    if let Err(e) = self.battery_level.notify(self.conn, &level, true).await {
                        error!("Failed to notify battery level: {:?}", e);
                    } else {
                        // The first report is sent, return to continue
                        return;
                    }
                }
                embassy_time::Timer::after_secs(2).await;
            }
        };

        // Try to do the first battery report in 30 seconds
        with_timeout(Duration::from_secs(30), first_report).await.ok();

        // Report the battery level.
        loop {
            let battery_status = self.wait_until_battery_status_available().await;

            // Check if there's a newer event, if not, use original battery status event
            let state = self.sub.try_next_message_pure().unwrap_or(battery_status);
            if let BatteryStatus::Available { level: Some(level), .. } = state.0
                && let Err(e) = self.battery_level.notify(self.conn, &level, true).await
            {
                error!("Failed to notify battery level: {:?}", e);
            }
        }
    }
    /// Wait until the battery status is available.
    /// To avoid unexpected wakeup, before reporting battery level, all conditions should be satistied:
    ///
    /// 1. There's a battery status update
    /// 2. There's a key press in last 1 minute, or timeout(30 minutes)
    /// 3. The keyboard is not in the sleep mode
    async fn wait_until_battery_status_available(&mut self) -> BatteryStatusEvent {
        loop {
            // Calculate timeout when reporting battery level
            let timeout = async {
                loop {
                    embassy_time::Timer::after_secs(1800).await;
                    // 30 minutes passed and the keyboard isn't in sleep mode: timeout
                    if !SLEEPING_STATE.load(Ordering::Acquire) {
                        break;
                    }
                }
            };

            // Wait until there are both battery status update and key pressing or timeout
            let (battery_status, last_press) =
                join(self.sub.next_message_pure(), select(timeout, LAST_KEY_TIMESTAMP.wait())).await;

            // Then check the value last press time
            let last_press = match last_press {
                Either::First(_) => Instant::now().as_secs() as u32,
                Either::Second(last_press) => last_press,
            };

            // Only report battery status if the last key action is less than 60 seconds ago
            let current_time = Instant::now().as_secs() as u32;
            if current_time.saturating_sub(last_press) < 60 {
                return battery_status;
            }
        }
    }
}
