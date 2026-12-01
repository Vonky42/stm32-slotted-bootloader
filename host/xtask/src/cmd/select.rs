use crate::print::print_slot;
use anyhow::{Context, Result};
use boot_core::SLOTS;

pub fn select_slot(slot: usize) -> Result<()> {
    let mut client = host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;
    let header = client.select_slot(slot)?;
    let slot = SLOTS[header.slot_number as usize];
    print!("Selected ");
    print_slot(&slot, &header, false);
    Ok(())
}
