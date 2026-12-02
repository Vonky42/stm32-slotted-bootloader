use crate::cargo;
use crate::cli::{SlotList, Transport};
use crate::cmd::scan::scan_slots;
use crate::print::print_slots;
use crate::probe;
use anyhow::{Context, Result};

/// Erases `slot` by flashing a single ERASED (0xFF) byte to it. Each flash is preceded by a complete sector erasion, thus this erases the whole sector / empties the slot
pub fn erase_slots(slots: &SlotList, via: Transport) -> Result<()> {
    println!("== Flash erasion can take 1 to 2 seconds per slot ==");
    match via {
        Transport::Probe => erase_slots_probe(&slots),
        Transport::Uart => {
            let mut client =
                host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;

            // TODO: will this for-loop work with the firmware state changes?
            for slot in slots.0.iter() {
                println!(
                    "Erasing slot {} ({:#010x}, {} KB)",
                    slot.index,
                    slot.region.base,
                    slot.region.length / 1024
                );

                let erased_slot = client.erase_slot(slot.index as usize)?;
                println!("Sucessfully erased slot {}", erased_slot);
            }

            println!("Remaining slots:");
            let slots = client.scan().context(
                "no answer from the bootloader. make sure it is in the menu (hold B1 at reset)",
            )?;
            print_slots(&slots);
            Ok(())
        }
    }
}

fn erase_slots_probe(slots: &SlotList) -> Result<()> {
    for slot in slots.0.iter() {
        let bin_path = cargo::firmware_dir()
            .join("target")
            .join("thumbv7em-none-eabihf")
            .join(format!("erase-slot{}.bin", slot.index));

        // STM32 erases the whole sector before flashing. A single ERASED byte (0xFF) write will thus cause hardware erase and cost only 1 byte of programming
        std::fs::write(&bin_path, vec![0xFF])?;

        println!(
            "erasing slot {} ({:#010x}, {} KB)",
            slot.index,
            slot.region.base,
            slot.region.length / 1024
        );

        probe::download_bin(&bin_path, slot.region.base)?;
    }
    probe::reset()?;

    println!("Remaining slots:");
    scan_slots(Transport::Uart, false)
}
