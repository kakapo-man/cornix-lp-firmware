//! Deep sleep: power a half off (nRF52840 System OFF) after a long time without
//! key input, and wake it with any key.
//!
//! The timeout is a runtime setting (never / 2 h / 4 h, see
//! `rmk::power_setting::DEEP_SLEEP_CHOICES_SECS`) changed with the Deep Sleep
//! key and kept in flash on both halves.
//!
//! When the timer of a half runs out, it publishes `DeepSleepRequestEvent`.
//! This processor receives it and powers the half off; on the central, the
//! split driver also forwards it, so the right half goes to sleep together with
//! the left one. Each half also keeps its own timer, so a half that missed the
//! request (link down) still sleeps.
//!
//! In System OFF everything stops, Bluetooth included. Only the GPIO "sense"
//! logic stays on: before powering off, every matrix column is driven high and
//! every row gets a pull-down with SENSE = high (this board's diodes are
//! col2row, so a pressed key pulls its row high). A key press then resets the
//! chip, which boots normally and reconnects; that first key is not typed.
//!
//! The half does not sleep while USB power is present.

use rmk::embassy_futures::select::{Either3, select3};
use embassy_nrf::pac;
use embassy_nrf::pac::gpio::vals;
use embassy_time::{Duration, Timer};
use rmk::event::{DeepSleepRequestEvent, EventSubscriber, publish_event};
use rmk::macros::processor;
use rmk::processor::{PollingProcessor, Processor};

/// A GPIO pin as `port * 32 + pin`, e.g. P1.10 = 42.
pub type PinNo = u8;

/// Pin number helper: `pin(1, 10)` for P1.10.
pub const fn pin(port: u8, n: u8) -> PinNo {
    port * 32 + n
}

/// Deep sleep processor. `cols` are the matrix outputs, `rows` the inputs.
#[processor(subscribe = [DeepSleepRequestEvent])]
pub struct DeepSleep {
    rows: &'static [PinNo],
    cols: &'static [PinNo],
    /// WS2812 power rail, switched off before sleeping.
    led_rail: PinNo,
}

impl DeepSleep {
    pub fn new(rows: &'static [PinNo], cols: &'static [PinNo], led_rail: PinNo) -> Self {
        Self { rows, cols, led_rail }
    }

    async fn on_deep_sleep_request_event(&mut self, _event: DeepSleepRequestEvent) {
        if usb_present() {
            defmt::info!("Deep sleep skipped: USB power present");
            return;
        }
        // Give the split driver time to forward the request to the right half.
        Timer::after(Duration::from_millis(500)).await;
        self.power_off();
    }

    /// Arm the key matrix as a wake-up source and enter System OFF.
    fn power_off(&self) -> ! {
        defmt::info!("Entering deep sleep");
        let port = |n: PinNo| if n < 32 { pac::P0 } else { pac::P1 };
        let idx = |n: PinNo| (n % 32) as usize;

        // LED rail off.
        port(self.led_rail).outclr().write(|w| w.set_pin(idx(self.led_rail), true));

        // Columns: outputs driven high.
        for &n in self.cols {
            port(n).outset().write(|w| w.set_pin(idx(n), true));
            port(n).pin_cnf(idx(n)).write(|w| {
                w.set_dir(vals::Dir::Output);
                w.set_input(vals::Input::Disconnect);
                w.set_pull(vals::Pull::Disabled);
                w.set_drive(vals::Drive::S0s1);
                w.set_sense(vals::Sense::Disabled);
            });
        }
        // Rows: inputs with pull-down, wake when one goes high.
        for &n in self.rows {
            port(n).pin_cnf(idx(n)).write(|w| {
                w.set_dir(vals::Dir::Input);
                w.set_input(vals::Input::Connect);
                w.set_pull(vals::Pull::Pulldown);
                w.set_drive(vals::Drive::S0s1);
                w.set_sense(vals::Sense::High);
            });
        }
        // Let the pins settle, then clear stale detect latches.
        cortex_m::asm::delay(64_000); // ~1 ms at 64 MHz
        pac::P0.latch().write_value(pac::gpio::regs::Latch(u32::MAX));
        pac::P1.latch().write_value(pac::gpio::regs::Latch(u32::MAX));

        cortex_m::asm::dsb();
        pac::POWER.systemoff().write(|w| w.set_systemoff(true));
        // System OFF takes effect at once; under a debugger it is only
        // emulated, so park here.
        loop {
            cortex_m::asm::wfe();
        }
    }
}

fn usb_present() -> bool {
    pac::POWER.usbregstatus().read().vbusdetect()
}

impl PollingProcessor for DeepSleep {
    fn interval(&self) -> Duration {
        // Not used: `polling_loop` below waits on the timeout itself.
        Duration::from_secs(3600)
    }

    async fn update(&mut self) {}

    async fn polling_loop(&mut self) -> ! {
        let mut sub = Self::subscriber();
        loop {
            let secs = rmk::power_setting::deep_sleep_timeout_secs();
            let timeout = async {
                if secs == 0 {
                    core::future::pending::<()>().await
                } else {
                    Timer::after_secs(secs.into()).await
                }
            };
            match select3(timeout, rmk::power_setting::wait_activity(), sub.next_event()).await {
                // Idle for the whole timeout: ask both halves to sleep. The
                // request comes back to this processor through `sub`.
                Either3::First(_) => {
                    if !usb_present() {
                        publish_event(DeepSleepRequestEvent);
                    }
                }
                // Key input or a setting change: start the timer again.
                Either3::Second(_) => {}
                Either3::Third(event) => self.process(event).await,
            }
        }
    }
}
