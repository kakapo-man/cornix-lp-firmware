# Unofficial Cornix LP firmware (steadier Bluetooth on Windows)

Unofficial firmware for the **Cornix LP** split keyboard. It aims to reduce two problems seen over Bluetooth on Windows:

- delayed input
- a single key press repeating, like `rrrrrr`

[日本語（詳細版）](README.ja.md)

> **Status:** on one Cornix LP with Windows 11, it feels steadier than before. Early use with the higher transmit power has been good, but it has not been confirmed over a longer period. This is not made by the manufacturer. Flash it at your own risk.

## How to use

**Flashing erases your keymap changes and all Bluetooth pairings.** First save your layout in Vial (`File → Save current layout`), download the [official firmware](https://github.com/jezailfunder/cornix-lp/tree/main) so you can go back, and have another keyboard ready.

1. [Build](#build) the two UF2 files. **Both halves must be flashed.**
2. Connect the right half by USB, double-press reset, and copy `cornix-right.uf2` to the drive that appears.
3. Do the same on the left half with `cornix-left.uf2`.
4. Remove the old Cornix entry in Windows Bluetooth settings and pair again.
5. Load your saved layout in [Vial](https://vial.rocks).

| Action (default keymap) | Keys |
| --- | --- |
| Switch to Bluetooth host 1 / 2 / 3 | Hold `MO(2)` or `MO(3)`, press the leftmost key in row 2 / 3 / 4 |
| Clear the current host's pairing | Hold `MO(3)`, press `B` |
| Clear the pairing between the halves | Hold `MO(3)`, hold `Q` for 5 seconds |
| Change how long the halves wait before power saving: never → 60 min → 120 min (`LR Sleep`) | Hold `MO(3)`, press `W` |
| Change the transmit power of both halves: 0 → 2 → 4 → 6 → 8 dBm (`TX Power`) | Hold `MO(3)`, press `E` |
| Change the deep sleep timeout: never → 2 h → 4 h (`Deep Sleep`) | Hold `MO(3)`, press `R` |
| Show the battery level of both halves (`Battery`) | Hold `MO(3)`, press `T` |

After `LR Sleep`, the left LED of the left half blinks purple: 1 = never, 2 = 60 min, 3 = 120 min. After `TX Power`, the same LED blinks cyan: 1 = 0 dBm, 2 = 2 dBm, 3 = 4 dBm, 4 = 6 dBm, 5 = 8 dBm. The value is also sent to the right half (its LEDs stay dark), or when the halves reconnect. It applies to the PC link and the link between the halves; searching before a connection always uses 8 dBm. Both settings are kept when the power is off and go back to their defaults (60 min, 8 dBm) when new firmware is flashed. In Vial, the keys are listed under User.

After that long without key input, each half powers off almost completely (deep sleep, Bluetooth included); the left half takes the right half with it. The LED blinks yellow when you change it: 1 = never, 2 = 2 h (default), 3 = 4 h. Press any key on each half to wake it; that key is not typed, and reconnecting takes 1 to 3 seconds. A half does not sleep while on USB power.

`Battery` shows the levels on the left half: first the left LED blinks for the left half, then the right LED for the right half. One blink per 20 % (1 = 0-20 %, 5 = 81-100 %); green above 60 %, yellow 21-60 %, red 20 % or less. One white blink means the level is not known yet (for example, the right half is not linked).

The right half now measures its own battery. The left half reports it to the PC as a second battery named `Right`, only when the level changes, so battery life is practically unaffected. Whether the PC shows a second battery depends on the PC; Windows Settings may show only one (the left half). The right half's LED now also shows the low-battery warning and the fully-charged pulse.

Key overrides can be set in Vial's Key Overrides tab (16 slots). They are stored as RMK forks, so the layer mask and the options are ignored, several kinds of trigger modifier mean "any of them" rather than "all of them", and unticking Enable deletes the entry.

Clear a host's pairing before using its slot with another PC. To unlock Vial, use the two ends of the left half's top row (`Tab` and `T` by default).

If Vial Web stalls at `Starting up...` over Bluetooth on Windows 11, close Vial and run the command below with Cornix connected. When it prints `Ready`, reopen [Vial Web](https://vial.rocks/) and click **Start Vial** within 60 seconds. This temporary Windows connection request also works with the previous firmware and leaves pairing and keymaps intact. USB on the left half is another option.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./tools/Start-VialBle.ps1
```

## What it is based on

- [numachang/cornix-rmk-custom](https://github.com/numachang/cornix-rmk-custom/tree/d5e7498bcd7f9c4861a26e587ad2d4e7842035be): Cornix wiring, LEDs and build setup
- [RMK `00a42c35`](https://github.com/rmk-rs/rmk/tree/00a42c35cc8b60e1b331c4c1226a906d9e81b6d4): the keyboard firmware library, copied to `vendor/rmk/` and modified
- [Official firmware](https://jezailfunder.com/pages/cornix-lp-firmware): the default ten-layer keymap

## What was changed, and why

The left half uses **one radio for both the PC and the right half**. Both links ran every 7.5 ms, and each reserved 7.5 ms per connection event, so they competed for the radio. The likely result is a late key release, which Windows treats as a held key. This is an inference from the settings and [Nordic's scheduling guide](https://github.com/nrfconnect/sdk-nrfxlib/blob/main/softdevice_controller/doc/scheduling.rst); the collisions were not measured directly.

| Change | Purpose | Where |
| --- | --- | --- |
| Reserve 2.5 ms per connection event, not 7.5 ms | Let both links fit | `vendor/rmk/rmk-macro/src/codegen/chip/chip_init.rs` |
| Talk to the PC every 15 ms, not 7.5 ms | Leave radio time for the right half | `vendor/rmk/rmk/src/ble/mod.rs` |
| Queue 64 key events, not 16, and allow 4 publishers, not 2 | Avoid lost releases and a crash when the PC link stalls | `keyboard.toml`, `[event.keyboard]` |
| Transmit at +8 dBm (the chip's maximum) on both halves, not 0 dBm | Strengthen the links to the PC and between the halves. The left half's battery should drain slightly faster (not measured). | `keyboard.toml`, `default_tx_power` |
| Keep scanning during debounce ([RMK #1237](https://github.com/rmk-rs/rmk/pull/1237)) | Stop noise from counting as a key press | `vendor/rmk/rmk/src/matrix.rs` |

Later measurements also showed that the Cornix signal reaches the PC weakly: a median of -84 dBm at +8 dBm output (7 samples), against -68 dBm for a Jiffy 75 (12 samples). At the original 0 dBm that would be about -92 dBm. One unit of each was measured once with `tools/Measure-Signal.ps1`. If input still stalls, try moving the PC's Bluetooth adapter close to the keyboard with a USB extension cable (not tested).

Other changes cover faster discovery after a disconnect, protection of existing pairings, resetting saved settings when the firmware changes, idle power and mouse wheel direction. The [Japanese README](README.ja.md) lists each one. To see every change since the original source was imported, run `git diff 522c745 -- vendor keyboard.toml src`.

## Build

You need stable Rust with the `thumbv7em-none-eabihf` target and `llvm-tools`, plus `flip-link`, libclang and Python 3. On Windows (tested):

```powershell
./tools/Build-Uf2.ps1
```

The files are written to `dist/`. `cargo make uf2` is also available but was not tested for this version.

If Windows reports a missing `sdc_soc.h`, run this in Cargo's `nrf-sdc` checkout:

```bat
mklink /J nrf-sdc-sys\third_party nrf-mpsl-sys\third_party
```

Most settings are in `keyboard.toml`. LED behaviour is in `src/ws2812.rs`.

## License

MIT or Apache-2.0, like the projects it is based on. RMK's license files are in `vendor/rmk/`.
