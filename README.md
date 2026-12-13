<div align="center">

# stm32-slotted-bootloader

**A bare-metal, `no_std` Rust bootloader for the STM32F411RE that hosts up to four independent firmware images, lets you pick which one to boot, and flashes new ones over UART.**

![Rust](https://img.shields.io/badge/Rust-2024_edition-orange?logo=rust)
![Target](https://img.shields.io/badge/target-thumbv7em--none--eabihf-blue)
![Board](https://img.shields.io/badge/board-Nucleo--F411RE-03234B?logo=stmicroelectronics)

</div>

---

## Overview

The bootloader sits in the first 32 KB of flash and manages four application slots that are executed **in-place**. Each application is ordinary `cortex-m-rt` firmware, linked for its slot and tagged with a small header. On reset the bootloader validates every slot and boots the first valid one. Holding the user button while resetting enters the boot menu, where you pick a slot with the button, or drive everything from your PC over UART.

- **4 slots**, each with its own header (name, version, size, CRC-32)
- **Two-stage validation**: header CRC, slot number and size first, then image CRC and vector table
- **LED + button menu**: debounced input, short press = next slot, long press = boot
- **UART control**: list, select, boot, erase and flash slots from the host over the ST-LINK virtual COM port. No debug probe needed for day-to-day use
- **Safe updates**: the slot header is written last, so an interrupted flash leaves an empty slot, never a half-valid one
- **`cargo xtask`**: one CLI to build, flash, erase, scan, select and boot, over UART (default) or `probe-rs`
- **Extensible**: plug in your own indicators and inputs through the `Indicator` and `MenuInput` traits, or change the slot layout ([details](#extending-the-bootloader))
- **Minimal changes to your application**: two lines turn a normal `cortex-m-rt` application into a slot image ([details](#writing-an-application))

## Getting started

**Requirements:** Rust (stable) with the `thumbv7em-none-eabihf` target, [`probe-rs`](https://probe.rs), and a Nucleo-F411RE.

```sh
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools
```

All `cargo xtask` commands are run **from the repository root**.

**1. Flash the bootloader** (once, over the debug probe):

```sh
cargo xtask flash bootloader            # add --log to stay attached for defmt output
```

**2. Enter the menu:** hold **B1** (blue button) and press **RESET** (black button), then release B1. UART commands only work while the bootloader is in its menu.

**3. Flash applications over UART:**

```sh
cargo xtask flash app blinky --slot 0
cargo xtask flash app pushy  --slot 1
```

Each flash shows a progress bar, verifies the slot on the target and prints the slot table afterwards.

**4. Check what is in flash:**

```sh
cargo xtask scan
# slot 0: valid 'blinky' v0.1.0 (… B of 65536 B (… %))
# slot 1: valid 'pushy' v0.1.0 (…)
# slot 2: Empty
# slot 3: Empty
```

**5. Boot something:**

```sh
cargo xtask boot 1                      # or `select 1`, then press-and-hold B1
```

> **Note:** A plain `probe-rs download` of an app ELF will **not** boot: its header is unpatched, so the bootloader rejects it. Always flash apps through `xtask`.

## Using the boot menu

On reset, the bootloader checks all four slots and boots the first valid one. To choose a different slot, hold B1 while pressing reset. This opens the boot menu, where the green LED (LD2) blinks *n + 1* times to show that slot *n* is selected.

| Input                    | Effect                                             |
|--------------------------|----------------------------------------------------|
| Short press              | Select the next valid slot                         |
| Hold for 1 s, release    | Boot the selected slot (LED stays on while held)   |
| No input for 30 s        | Boot the selected slot                             |

If no valid slot is detected, the LED flashes rapidly and the bootloader stays in the menu. The button and UART work side by side: whichever input acts first wins.

## Controlling it from the host

While the bootloader is active, `xtask` talks to the bootloader over UART.

| Command                              | Does                                                        |
|--------------------------------------|-------------------------------------------------------------|
| `scan`                               | List the four slots as the bootloader sees them             |
| `select <n>`                         | Select slot *n* (the LED follows)                           |
| `boot [n]`                           | Boot slot *n*, or the current selection if *n* is omitted   |
| `flash app <name> --slot <n>`        | Build, patch and write an application into slot *n*         |
| `erase <slots>`                      | Erase slots, e.g. `erase 1,3` or `erase all`                |

`scan`, `flash app` and `erase` also accept `--via probe` to go through `probe-rs` instead, which works without the menu (`scan --via probe --under-reset` for a sleeping target). Flashing the bootloader itself always uses the probe. Any build accepts `--release`, `--profile <p>` and `--features a,b`.

If a command reports *no answer from the bootloader*, the board isn't in the menu: hold B1 and press RESET, then try again.

## Writing an application

1. Add a `build.rs` that calls `boot_core::emit_application_memory_x_from_env()`.
2. Add `boot_core::slot_header!();` once in `main.rs`.
3. Flash it with `cargo xtask flash app <name> --slot <n> [OPTIONS]`.

`xtask` builds the application for the given slot, converts the ELF to a binary, writes the size and CRCs into the header, and sends it to the bootloader (or flashes it with the probe).

**That's all an app needs.** It is still a normal `cortex-m-rt` binary that can use any HAL, the bare PAC, interrupts or RTIC. There is no bootloader-specific startup code and no runtime dependency on the bootloader: `boot-core` only adds a constant header and the generated `memory.x`, and the bootloader sets up `VTOR` and the stack pointer before jumping.

## How it works

### Flash layout

| Sectors | Address       | Size        | Use                                  |
|:-------:|---------------|-------------|--------------------------------------|
| 0–1     | `0x0800_0000` | 32 KB       | Bootloader                           |
| 2–3     | `0x0800_8000` | 2 × 16 KB   | *Reserved: persistent config (planned)* |
| 4       | `0x0801_0000` | 64 KB       | Slot 0                               |
| 5       | `0x0802_0000` | 128 KB      | Slot 1                               |
| 6       | `0x0804_0000` | 128 KB      | Slot 2                               |
| 7       | `0x0806_0000` | 128 KB      | Slot 3                               |

> ⚠️ **MCU-specific:** This layout is specific to the **STM32F411RE** (512 KB flash, 128 KB RAM). The slot sizes follow its uneven sector map (4 × 16 KB, then 64 KB, then 3 × 128 KB). See [Extending the bootloader](#extending-the-bootloader) to change it.

Each slot's application starts with a `0x200`-byte header, followed by the vector table. Both the header and the linker scripts (`memory.x`) are generated from `boot-core`. Your application will not compile if it does not fit in its slot, and the layout itself is checked at compile time.

### UART updates

Every message is a small binary frame (`[tag][payload][CRC-32]`, COBS-encoded, `0x00`-delimited), so a corrupt or partial frame is simply dropped and the next one resynchronises. The frame format lives in `boot-core` and is shared by the bootloader and the host tools, so the two sides can't drift apart.

A flash goes like this:

```
host                                    bootloader
 │-- Write { slot, size } -------------> │  check size, erase slot
 │<------------------------ Erased ----- │
 │-- Data (1 KB) ----------------------> │  header bytes kept in RAM, rest → flash
 │<------------------ Written { total } -│
 │              … one chunk at a time …  │
 │<------------------------ Updated ---- │  header written last, slot re-validated
```

The size is checked before anything is erased. If the host stops sending (Ctrl-C, unplugged cable), the bootloader gives up after 2 s and returns to the menu with the slot left `Empty`.

### Repository layout

```
.
├── firmware/                   # thumbv7em-none-eabihf workspace
│   ├── bootloader/             # the bootloader binary: board setup, flash storage, wiring
│   ├── crates/
│   │   ├── boot-core/          # layout, SlotHeader, CRC, patching, validation, UART protocol (no_std, shared with host)
│   │   ├── boot-logic/         # outer loop, menu, UART transfer, inputs, indicators (HAL-agnostic)
│   │   └── boot-backend/       # clock, jump_to_slot (Cortex-M specific)
│   └── applications/
│       ├── blinky/             # toggles LD2 from a TIM2 interrupt
│       └── pushy/              # mirrors the B1 button onto LD2
└── host/                       # host workspace (std)
    ├── xtask/                  # the CLI: build / flash / erase / scan / select / boot
    └── crates/
        ├── host-core/          # external tool runner, ELF -> bin
        └── host-uart/          # UART protocol client
```

`boot-logic` decides what happens and only reaches hardware through what `main` hands it (traits and function values), so it builds and runs on the host. `boot-core` has tests for the wire format and slot validation:

```sh
cargo test-core-default # or `cargo test-core` for cleaner nextest output
```

## Extending the bootloader

The bootloader keeps the menu logic separate from the hardware, so most changes touch a single file or add a new type.

**Custom indicators.** The menu doesn't know what an LED or a serial port is. It drives anything that implements `boot_logic::Indicator`:

```rust
pub trait Indicator {
    fn show_selection(&mut self, slot: usize, info: &SlotHeader, now: Instant);
    fn show_boot_pending(&mut self, slot: usize, info: &SlotHeader, now: Instant);
    fn show_updating(&mut self, now: Instant);
    fn show_error(&mut self, now: Instant);
    fn tick(&mut self, now: Instant);
    fn show_scan(&mut self, slots: &Slots);
    fn flush(&mut self);
    fn report_error(&mut self, error: &CommandError, now: Instant);
}
```

`LedIndicator` and `UartIndicator` are the built-in implementations; an implementation leaves empty whatever it can't show. A tuple of two indicators is itself an indicator, which is how `main.rs` drives the LED and UART at once. A small display would be one more implementation, and since it receives the slot's header, it could show the app name and version.

**Custom inputs.** Input works the same way. Any `boot_logic::MenuInput` turns raw input into menu commands (`Next`, `Arm`, `Boot`, `SelectSlot`, …):

```rust
pub trait MenuInput {
    fn poll(&mut self, now: Instant) -> Option<MenuCommand>;
}
```

`SingleButton` (debounced, short and long press) and `UartInput` are the built-in implementations, combined as a tuple in `main.rs`. Two buttons or a rotary encoder would just be other `MenuInput` types.

**Slot layout.** `firmware/crates/boot-core/src/layout/` is the reference point for the flash sectors, the bootloader region, RAM, and the application slots. To use different slot sizes or another STM32, edit it there. For a different chip, also update the clock and pin setup in `bootloader/src/board.rs`.

## Status

The bootloader boots validated slots, has a working LED/button menu, and can be fully controlled and updated over UART. See the [changelog](CHANGELOG.md) for what changed in each release.

**Planned**
- Robust handoff: reset clocks and peripherals before jumping
- Let applications reboot into bootloader (`boot-core` API)
- Persistent boot config (sectors 2 and 3), swap-style

---

<sub>A learning project for bare-metal Rust on STM32, built on <code>stm32f4xx-hal</code> 0.23, <code>cortex-m-rt</code>, and <code>probe-rs</code>.</sub>