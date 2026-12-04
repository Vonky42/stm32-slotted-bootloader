#![no_std]
#![no_main]

#[macro_use]
mod fmt;
mod board;
mod storage;

use crate::{board::Board, storage::FlashStorage};
use boot_backend::jump_to_slot;
use boot_core::{Duration, FrameReader, Region, Storage, default_slot, scan_slots};
use boot_logic::{
    Action, BootMenu, Indicator, LedIndicator, SingleButton, indicator::uart::UartIndicator,
    input::uart::UartInput, run,
};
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

    let mut storage = FlashStorage::new(board.flash);

    // DEBUG
    // ==================================================
    let slot = SLOTS[3];
    let base = slot.region.base;
    storage.erase(&slot).unwrap();
    storage.write(base, &[0xDE, 0xAD, 0xBE, 0xEF]).unwrap();
    storage.write(base + 4, &[1, 2, 3, 4, 5]).unwrap();

    let a = storage.read(Region { base, length: 4 });
    let b = storage.read(Region {
        base: base + 3,
        length: 7,
    });
    defmt::info!("a = {=[u8]:x}, b = {=[u8]:x}", a, b);
    assert_eq!(a, &[0xDE, 0xAD, 0xBE, 0xEF]);
    assert_eq!(b, &[0xEF, 1, 2, 3, 4, 5, 0xFF]);
    // ==================================================

    // Scan the flash slots
    let slots = scan_slots(&storage);

    // DEBUG
    use boot_core::{HEADER_SIZE, SLOTS};
    for (index, r) in slots.iter().enumerate() {
        let slot = SLOTS[index];
        match &r {
            Ok(header) => {
                let (major, minor, patch) = header.version_parts();
                let size = header.image_size + HEADER_SIZE;
                let permille = (size * 1000) / slot.region.length;
                debug!(
                    "slot {}: valid '{=str}' v{}.{}.{} ({} B of {} B ({}.{} %))",
                    index,
                    header.name(),
                    major,
                    minor,
                    patch,
                    size,
                    slot.region.length,
                    permille / 10,
                    permille % 10
                );
            }
            Err(err) => debug!("slot {}: {}", index, err),
        }
    }

    // Holding the user button and the reset button enters the boot menu
    // if !board.button_pressed() {
    //     if let Some(slot) = default_slot(&slots) {
    //         jump_to_slot(slot);
    //     }
    // }
    // DEBUG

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
    jump_to_slot(slot);
}
