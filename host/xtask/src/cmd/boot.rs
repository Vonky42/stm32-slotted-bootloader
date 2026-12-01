use crate::print::print_slot;
use anyhow::{Context, Result};
use boot_core::{SLOTS, Slot};

pub fn boot(slot: Option<Slot>) -> Result<()> {
    let slot: Option<usize> = slot.map(|s| s.index as usize);
    let mut client = host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;
    let header = client.boot_slot(slot)?;
    let slot = SLOTS[header.slot_number as usize];
    print!("Booting ");
    print_slot(&slot, &header, false);
    Ok(())
}
