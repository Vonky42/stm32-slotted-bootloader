// Flash memory layout split into slots
/* The STM32F411RE 512KB Flash memory is split into
   erase-sectors as follows:
-----------------------------------------------------
Sector 0 | 0x0800 0000 - 0x0800 3FFF | 16 Kbytes
Sector 1 | 0x0800 4000 - 0x0800 7FFF | 16 Kbytes
Sector 2 | 0x0800 8000 - 0x0800 BFFF | 16 Kbytes
Sector 3 | 0x0800 C000 - 0x0800 FFFF | 16 Kbytes
Sector 4 | 0x0801 0000 - 0x0801 FFFF | 64 Kbytes
Sector 5 | 0x0802 0000 - 0x0803 FFFF | 128 Kbytes
Sector 6 | 0x0804 0000 - 0x0805 FFFF | 128 Kbytes
Sector 7 | 0x0806 0000 - 0x0807 FFFF | 128 Kbytes
----------------------------------------------------- */

// TODO: add compile time checks for sectors/slots

mod region;
mod sector;
mod slot;

pub use region::*;
pub use sector::*;
pub use slot::*;

/// Bootloader (sectors 0-1)
pub const BOOTLOADER: Region = Region::from_sectors(0..=1);

/// Persistent swap-style config (sectors 2-3)
pub const _CONFIG: Region = Region::from_sectors(2..=3);

/// Ram
pub const RAM: Region = Region::new(0x20000000, 128 * K);

// KB constant
const K: u32 = 1024;

/// Flash base address
pub const FLASH_BASE: u32 = 0x0800_0000;
