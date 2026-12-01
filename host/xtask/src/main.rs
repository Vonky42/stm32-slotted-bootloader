mod cargo;
mod cli;
mod cmd;
mod print;
mod probe;

use anyhow::Result;
use clap::Parser;
use cli::*;
use cmd::{
    erase::erase_slot,
    flash::{flash_app, flash_bootloader},
    scan::scan_slots,
};

use crate::cmd::{boot::boot, select::select_slot};

fn main() -> Result<()> {
    let cli = Cli::parse().cmd;
    match cli {
        Cmd::Flash { ref target } => match target {
            FlashTarget::Bootloader { build, log } => flash_bootloader(&build, *log),
            FlashTarget::App(application) => flash_app(application),
        },
        Cmd::Erase { slot } => erase_slot(&slot),
        Cmd::Scan { under_reset, via } => scan_slots(via, under_reset),
        Cmd::Boot { slot } => match slot {
            Some(s) => boot(s.index as usize),
            None => Ok(()), // TODO: boot the selected slot
        },
        Cmd::Select { slot } => select_slot(slot.index as usize),
    }
}
