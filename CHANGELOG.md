# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-13

### Added

- UART control from host: `xtask scan`, `select`, `boot`, `erase`, and `flash app` all communicate over UART by default from now on (`--via uart`, `--via probe` to use probe-rs). This functionality stems from the UART MenuInput and Indicator implementations.
- Flashing an application over uart provides a progress bar alongside post-transfer slot verification.
- UART protocol: frames of format `[tag][payload][crc]` encoded using COBS. `Command`s sent to bootloader, `Event`s received by host. Frame reader to construct frames from bytes.
- `xtask erase` accepts several slots (`1,3`) or `all`
- Errors as a result of a host `Command` are reported to back the host (xtask receives `Event`).
- Tests for `boot-core`, specifically the UART protocol and slot validation. Additional compile-time checks have been created for Sector and Slot overlapping.

### Changed
- Renamed `boot-frontend` to `boot-logic`. The main bootloader loop is found in `run.rs` which enters the `BootMenu` or Transfer loop (`xtask erase / xtask flash app`).
- Flash access goes through a `Storage` trait (`FlashStorage` on target, `MemStorage` on the host for tests).
- Host code split into `xtask`, `host-core`, and `host-uart`.
- `boot-backend` now only contains the clock and the jump to application (`cortex-m` specific).
- Split `boot-core/src/layout.rs` into a submodule `layout`

### Fixed
- Pressing RESET while a probe-rs connection is active no longer catches a reset, which previously bricked the controller.

Bootloader flash size: 17252 bytes

## [0.1.0] - 2026-11-27

### Added

#### Bootloader
- Bootloader for the STM32F411RE (Nucleo-F411RE) with four execute-in-place application slots (64 KB + 3 × 128 KB) behind a 32 KB bootloader region.
- Slot scan at reset; boots the first valid slot unless B1 is held.
- Boot menu: hold B1 at reset to enter. A short press cycles through valid slots (LD2 blinks the slot number), holding for 1 s arms the selected slot (LED solid), and releasing boots it. The LED flashes rapidly when no valid slot is found.
- Menu timeout: boots the selected slot after 30 s of inactivity.
- 20 ms button debouncing; timing based on the DWT cycle counter (no timers or interrupts).
- Clean handoff to the application: disables interrupts and SysTick, clears NVIC enable/pending bits, sets `VTOR` to the slot's vector table and re-enables interrupts before jumping.
- Optional `defmt` feature (default) for RTT logging and `panic-probe`; can be disabled to build without logging.

#### Slot images
- Slot header (`slot_header!()`) carrying the slot number, application name, version, image size and CRC-32s.
- Two-stage validation: header (magic, header CRC, slot number, size), then image (image CRC, initial stack pointer and reset vector). Rejections are reported as `SlotError` (`Empty`, `BadMagic`, `BadHeaderCrc`, `WrongSlot`, `BadSize`, `BadImageCrc`, `BadVectors`).
- Generated `memory.x` for the bootloader and for each application slot. No hand-written linker scripts.

#### Crates
- `boot-core`: shared by firmware and host tools. Contains the layout, header, CRC, validation,
  header patching, time types and `memory.x` generation.
- `boot-backend`: slot scanning, clock and `jump_to_slot` (Cortex-M specific).
- `boot-frontend`: hardware-independent menu state machine with the `Indicator` and `MenuInput` traits, plus the `LedIndicator` and `SingleButton` implementations.

#### Tooling
- `cargo xtask` commands: `flash bootloader [--log]`, `flash app <name> --slot <n>`,
  `erase --slot <n>` and `scan [--under-reset]`.
- `xtask` build options: `--release`, `--profile` and `--features`.
- `flash app` builds the application for its slot, converts the ELF to a bounds-checked binary, patches the header and flashes it via probe-rs.
- `scan` reads all slots from the host and runs the same validation as the bootloader. It shows each slot's name, version and size, or why the slot was rejected.

#### Examples
- `blinky`: toggles LD2 from a TIM2 interrupt.
- `pushy`: mirrors B1 onto LD2.

[Unreleased]: https://github.com/Vonky42/stm32-slotted-bootloader/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/Vonky42/stm32-slotted-bootloader/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Vonky42/stm32-slotted-bootloader/releases/tag/v0.1.0