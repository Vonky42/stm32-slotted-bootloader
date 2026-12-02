use crate::Storage;

use super::{SLOTS, Slots, validate};

/// Scan the application slots and log debug info
pub fn scan_slots(storage: &impl Storage) -> Slots {
    core::array::from_fn(|index| {
        let slot = SLOTS[index];
        validate(storage, slot)
    })
}

/// Returns the index of the defualt slot to boot into
/// TODO: to be replaced by persistent storage rather than first valid slot
pub fn default_slot(slots: &Slots) -> Option<usize> {
    slots.iter().position(|slot| slot.is_ok())
}
