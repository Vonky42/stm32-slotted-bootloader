use super::{K, Region};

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
