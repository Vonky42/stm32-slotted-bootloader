use boot_core::{HEADER_SIZE, SLOTS, Slot, SlotHeader, Slots};

pub fn print_slots(slots: &Slots) {
    println!();
    for (slot, entry) in SLOTS.iter().zip(slots) {
        match entry {
            Ok(header) => {
                print_slot(slot, header, true);
            }
            Err(e) => println!("slot {}: {e:?}", slot.index),
        }
    }
}

pub fn print_slot(slot: &Slot, header: &SlotHeader, validity: bool) {
    let (major, minor, patch) = header.version_parts();
    let size = header.image_size + HEADER_SIZE;
    let permille = (size * 1000) / slot.region.length;
    if validity {
        println!(
            "slot {}: valid '{}' v{}.{}.{} ({} B of {} B ({}.{} %))",
            slot.index,
            header.name(),
            major,
            minor,
            patch,
            size,
            slot.region.length,
            permille / 10,
            permille % 10
        );
    } else {
        println!(
            "slot {}: '{}' v{}.{}.{} ({} B of {} B ({}.{} %))",
            slot.index,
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
}
