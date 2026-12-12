use super::{K, Region};

/// Hardware flash sectors. Refer to the hardware reference manual when setting
/// these. The only important thing is that sector boundaries (start and end)
/// align with the boards hardware sectors. This array has to be in increasing
/// memory address space order.
pub const SECTORS: [Region; 8] = [
    // Sector 0
    Region {
        base: 0x0800_0000,
        length: 16 * K,
    },
    // Sector 1
    Region {
        base: 0x0800_4000,
        length: 16 * K,
    },
    // Sector 2
    Region {
        base: 0x0800_8000,
        length: 16 * K,
    },
    // Sector 3
    Region {
        base: 0x0800_C000,
        length: 16 * K,
    },
    // Sector 4
    Region {
        base: 0x0801_0000,
        length: 64 * K,
    },
    // Sector 5
    Region {
        base: 0x0802_0000,
        length: 128 * K,
    },
    // Sector 6
    Region {
        base: 0x0804_0000,
        length: 128 * K,
    },
    // Sector 7
    Region {
        base: 0x0806_0000,
        length: 128 * K,
    },
];

// Compile-time check that sectors do not overlap
const _: () = {
    let mut i = 1;
    while i < SECTORS.len() {
        assert!(
            SECTORS[i - 1].end() <= SECTORS[i].base,
            "sectors overlap or are not sorted"
        );
        i += 1;
    }
};
