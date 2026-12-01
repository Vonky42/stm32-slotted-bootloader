use anyhow::{Context, Result, anyhow, bail};
use boot_core::{HEADER_SIZE, Slot};
use object::{
    Endianness, elf,
    read::elf::{ElfFile32, ProgramHeader},
};
use std::path::Path;
use std::process::Command;

/// Run the `cmd` command
pub fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd
        .status()
        .with_context(|| format!("faile to run {:?} (is it installed?)", cmd.get_program()))?;
    if !status.success() {
        bail!("{:?} failed with {status}", cmd.get_program());
    }

    Ok(())
}

pub fn elf_to_bin(elf_path: &Path, slot: Slot) -> Result<Vec<u8>> {
    let data =
        std::fs::read(elf_path).with_context(|| format!("reading {}", elf_path.display()))?;
    let data = &*data;

    let elf = ElfFile32::<Endianness>::parse(data)?;
    let e = elf.endian();
    let mut bin = Vec::new();

    for program_header in elf.elf_program_headers() {
        if program_header.p_type(e) != elf::PT_LOAD || program_header.p_filesz(e) == 0 {
            continue;
        }

        let addr = program_header.p_paddr(e);
        let bytes = program_header
            .data(e, data)
            .map_err(|_| anyhow!("bad segment at {addr:#x}"))?;
        let end = addr + bytes.len() as u32;
        if addr < slot.region.base || end > slot.region.end() {
            bail!(
                "segment {:#010x}..{:#010x} is outside the slot boundaries {:#010x}..{:#010x}",
                addr,
                end,
                slot.region.base,
                slot.region.end(),
            );
        }

        let offset = (addr - slot.region.base) as usize;
        // Patch gaps with 0xFF (ERASED bytes)
        if bin.len() < offset + bytes.len() {
            bin.resize(offset + bytes.len(), 0xFF);
        }
        bin[offset..offset + bytes.len()].copy_from_slice(bytes);
    }

    if bin.len() < HEADER_SIZE as usize + 8 {
        bail!("no image found after the header. Make sure slot_header!() is used in the app!");
    }

    Ok(bin)
}
