use boot_core::{CommandError, Slot, Storage};

pub fn run(slot: &Slot, size: u32, storage: &mut impl Storage) -> Result<(), CommandError> {
    debug!("transfer run entered");

    // Check size
    if size > slot.region.length {
        debug!("[TRANSFER]: transfer size is larger that slot");
        return Err(CommandError::Flash);
    }

    // Erase the slot first. STM32 can only write 1 to 0 to so we need a clean slate of 0xFF
    storage.erase(slot).map_err(|_| {
        debug!("erase of slot {} failed", slot.index);
        CommandError::Flash
    })?;

    // TODO: transfer pingpong ahhhhh loop

    Ok(())
}
