use anyhow::{Context, Result};

pub fn boot(slot: usize) -> Result<()> {
    let mut client = host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;

    let booting = client.boot(slot)?;

    println!("Booting flash slot {booting}");
    Ok(())
}

// use crate::cli::Transport;
// use crate::print::print_slots;
// use crate::probe;
// use anyhow::{Context, Result};

// pub fn scan_slots(via: Transport, under_reset: bool) -> Result<()> {
//     match via {
//         Transport::Probe => {
//             let slots = probe::scan_slots(under_reset)?;
//             print_slots(&slots);
//             Ok(())
//         }
//         Transport::Uart => {
//             // Note: automatically picks the first available ST-LINK port
//             let mut client =
//                 host_uart::Client::open(None).with_context(|| format!("opening {port}"))?;

//             let slots = client.scan().context(
//                 "no answer from the bootloader. make sure it is in the menu (hold B1 at reset)",
//             )?;
//             print_slots(&slots);
//             Ok(())
//         }
//     }
// }
