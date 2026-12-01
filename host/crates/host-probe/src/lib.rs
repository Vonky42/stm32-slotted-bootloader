use anyhow::{Context, Result};
use boot_core::CHIP;
use boot_core::{SLOTS, Slot, SlotError, SlotHeader, Slots, validate_header, validate_image};
use core::mem::size_of;
use host_core::run;
use probe_rs::{Core, MemoryInterface};
use probe_rs::{Permissions, Session, SessionConfig, probe::list::Lister};
use std::path::Path;
use std::process::Command;

enum ScanError {
    Slot(SlotError),
    Probe(probe_rs::Error),
}
impl From<SlotError> for ScanError {
    fn from(e: SlotError) -> Self {
        ScanError::Slot(e)
    }
}
impl From<probe_rs::Error> for ScanError {
    fn from(e: probe_rs::Error) -> Self {
        ScanError::Probe(e)
    }
}

pub fn download_elf(elf: &Path) -> Result<()> {
    run(Command::new("probe-rs")
        .args(["download", "--chip", CHIP])
        .arg(elf))
}

pub fn reset() -> Result<()> {
    run(Command::new("probe-rs").args(["reset", "--chip", CHIP]))
}

pub fn run_elf(elf: &Path) -> Result<()> {
    run(Command::new("probe-rs")
        .args(["run", "--chip", CHIP])
        .arg(elf))
}

pub fn download_bin(bin_path: &Path, base: u32) -> Result<()> {
    run(Command::new("probe-rs")
        .args([
            "download",
            "--chip",
            CHIP,
            "--binary-format",
            "bin",
            "--base-address",
            &format!("{base:#x}"),
        ])
        .arg(bin_path))
}

pub fn attach() -> anyhow::Result<Session> {
    Session::auto_attach(CHIP, SessionConfig::default()).with_context(|| {
        format!(
            "attaching to {} (make sure probe is connected and not in use)",
            CHIP
        )
    })
}

// UNTESTED
pub fn attach_under_reset() -> anyhow::Result<Session> {
    let probes = Lister::new().list_all();
    let probe = probes.first().context("no debug probe found")?.open()?;
    Ok(probe.attach(CHIP, Permissions::default())?)
}

/// Scan the bootloaders flash slots using probe-rs
pub fn scan_slots(under_reset: bool) -> Result<Slots> {
    let mut session = if under_reset {
        attach_under_reset()?
    } else {
        attach()?
    };

    let mut core = session.core(0)?;

    // Scan slots into entries array
    let mut slots: Slots = core::array::from_fn(|_| Err(SlotError::Empty));
    for (entry, slot) in slots.iter_mut().zip(SLOTS) {
        *entry = match scan_slot(&mut core, slot) {
            Ok(header) => Ok(header),
            Err(ScanError::Slot(e)) => Err(e),
            Err(ScanError::Probe(e)) => return Err(e.into()),
        }
    }
    Ok(slots)
}

/// Scan a single flash sector `slot` using a probe-rs session core
fn scan_slot(core: &mut Core, slot: Slot) -> Result<SlotHeader, ScanError> {
    let mut header_bytes = [0u8; size_of::<SlotHeader>()];
    core.read(slot.region.base as u64, &mut header_bytes)?;

    let header = SlotHeader::from_bytes(&header_bytes);
    validate_header(slot, &header)?;

    let mut image = vec![0u8; header.image_size as usize];
    core.read(slot.application_region().base as u64, &mut image)?;
    validate_image(slot, &header, &image)?;

    Ok(header)
}
