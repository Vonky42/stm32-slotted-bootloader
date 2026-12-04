#![cfg_attr(not(feature = "build"), no_std)]

#[macro_use]
mod fmt;

mod crc;
mod header;
mod layout;
#[cfg(feature = "build")]
mod memory_x;
mod patch;
mod protocol;
mod scan;
mod storage;
mod time;
mod validate;

pub const CHIP: &str = "STM32F411RETx";
pub const BOOTLOADER_NAME: &str = "stm32-slotted-bootloader";

pub use crc::*;
pub use header::*;
pub use layout::*;
#[cfg(feature = "build")]
pub use memory_x::{Image, emit_application_memory_x_from_env, emit_memory_x};
pub use patch::*;
pub use protocol::*;
pub use scan::*;
pub use storage::*;
pub use time::*;
pub use validate::*;
