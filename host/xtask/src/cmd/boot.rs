use anyhow::{Context, Result};

pub fn boot(slot: usize) -> Result<()> {
    let mut client = host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;

    let booting = client.boot(slot)?;

    println!("Booting flash slot {booting}");
    Ok(())
}
