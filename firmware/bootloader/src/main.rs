#![no_std]
#![no_main]

#[macro_use]
mod fmt;
mod board;
mod storage;

use crate::{board::Board, storage::FlashStorage};
use boot_backend::jump_to_slot;
use boot_core::{Duration, FrameReader, default_slot, print_scan, scan_slots};
use boot_logic::{LedIndicator, SingleButton, UartIndicator, UartInput};
use cortex_m_rt::entry;

// Debug logging
#[cfg(feature = "defmt")]
use {defmt_rtt as _, panic_probe as _};
#[cfg(not(feature = "defmt"))]
#[inline(never)]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

/// How long the bootmenu allows inactivity before booting into the default slot / selected slot (TODO)
// pub const MENU_TIMEOUT: Option<Duration> = Some(Duration::from_millis(30_000)); // 30 seconds
pub const MENU_TIMEOUT: Option<Duration> = None; // DEBUG

#[entry]
fn main() -> ! {
    // Initialized peripherals
    let mut board = Board::init();

    // let enter_menu = board.button_pressed();

    let storage = FlashStorage::new(board.flash);

    // Scan the flash slots
    let slots = scan_slots(&storage);
    print_scan(&slots); // defmt

    // Holding the user button and the reset button enters the boot menu
    // if !enter_menu {
    //     if let Some(slot) = default_slot(&slots) {
    //         jump_to_slot(slot);
    //     }
    // }

    let now = boot_backend::clock::now();
    let (tx, rx) = board.uart.split();
    let reader = FrameReader::new();

    // Menu Indicator(s)
    let mut indicator = (LedIndicator::new(board.ld2, now), UartIndicator::new(tx));

    // Input(s)
    let mut input = (
        SingleButton::new(board.button, now),
        UartInput::new(rx, reader),
    );

    // Start the main bootloader logic & menu
    let slot = boot_logic::run(
        slots,
        &mut input,
        &mut indicator,
        MENU_TIMEOUT,
        || boot_backend::clock::now(),
        storage,
    );

    // TODO: de-init uart peripherals

    // Perform the boot jump
    jump_to_slot(slot);
}
