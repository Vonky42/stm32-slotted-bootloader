use crate::cargo;
use crate::cli::*;
use crate::cmd::scan::scan_slots;
use crate::print::print_slot;
use crate::probe;
use anyhow::{Context, Result, bail};
use boot_core::{BOOTLOADER_NAME, HEADER_SIZE, patch};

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
            // TODO: once persistent config is implemented make it so the bootloader menu is entered after this reset
            // TODO: or allow --no-reset which might be unsafe but a user problem to execute it
        }
        Transport::Uart => {
            let mut client =
                host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;

            // TODO
            let header = client.flash_slot(application.slot.index as usize, &bin)?;

            bail!("UART flashing has not been implemented yet! Please use Probe-rs using ST-LINK")
        }
    }

    println!("Bootloader now contains:");
    scan_slots(Transport::Uart, false)
}
