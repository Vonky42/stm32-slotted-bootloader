use crate::cargo;
use crate::cli::*;
use crate::cmd::scan::scan_slots;
use crate::print::print_slots;
use crate::probe;
use anyhow::{Context, Result};
use boot_core::{BOOTLOADER_NAME, HEADER_SIZE, patch};
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

/// Flashses the bootloader
pub fn flash_bootloader(build_args: &BuildArgs, log: bool) -> Result<()> {
    let elf = cargo::build(BOOTLOADER_NAME, build_args, &[])?;
    if log {
        probe::run_elf(&elf)
    } else {
        probe::download_elf(&elf)?;
        probe::reset()
    }
}

/// Flashes an applcation
pub fn flash_app(application: &FlashApp) -> Result<()> {
    let elf = cargo::build(
        &application.name,
        &application.build,
        &[("BOOT_SLOT", application.slot.index.to_string())],
    )?;
    let bin_path = elf.with_extension(format!("slot{}.bin", application.slot.index.to_string()));

    let mut bin = host_core::elf_to_bin(&elf, application.slot)?;

    let (header, image) = bin
        .split_first_chunk_mut::<{ HEADER_SIZE as usize }>()
        .context("binary is shorter than the slot header")?;
    patch(header, image);

    std::fs::write(&bin_path, &bin)?;
    println!(
        "{}: built for slot {}, {} B -> {:#010x}",
        application.name,
        application.slot.index,
        bin.len(),
        application.slot.region.base
    );

    match application.via {
        Transport::Probe => {
            probe::download_bin(&bin_path, application.slot.region.base)?;
            probe::reset()?;
            println!("Bootloader now contains:");
            scan_slots(Transport::Probe, true)
        }
        Transport::Uart => {
            // Open UART client
            let mut client =
                host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;

            // Progress bar
            let bar = ProgressBar::new(bin.len() as u64);
            bar.set_style(ProgressStyle::with_template("{msg:>8} [{bar:40.cyan/blue}] {bytes:>9}/{total_bytes} {binary_bytes_per_sec:>11} eta {eta}",)?.progress_chars("=> "));
            bar.set_message("erasing");
            bar.enable_steady_tick(Duration::from_millis(100));

            let header = client.flash_slot(application.slot.index as usize, &bin, |progress| {
                if progress > 0 {
                    bar.set_message("writing");
                }
                bar.set_position(progress as u64);
            });

            match &header {
                Ok(_) => bar.finish_with_message("done"),
                Err(_) => bar.abandon_with_message("failed"),
            }

            let header = header?;
            println!("Sucessfully flashed application: {}", header.name());

            println!("Bootloader now contains:");
            let slots = client.scan().context(
                "no answer from the bootloader. make sure it is in the menu (hold B1 at reset)",
            )?;
            print_slots(&slots);
            Ok(())
        }
    }
}
