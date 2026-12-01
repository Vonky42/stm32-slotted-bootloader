use boot_core::{HEADER_SIZE, SLOTS, Slots};

pub fn print_slots(slots: &Slots) {
    println!();
    for (slot, entry) in SLOTS.iter().zip(slots) {
        match entry {
            Ok(header) => {
                let (major, minor, patch) = header.version_parts();
                let size = header.image_size + HEADER_SIZE;
                let permille = (size * 1000) / slot.region.length;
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
            }
            Err(e) => println!("slot {}: {e:?}", slot.index),
        }
    }
}
