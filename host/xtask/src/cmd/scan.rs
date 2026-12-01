use crate::cli::Transport;
use crate::print::print_slots;
use crate::probe;
use anyhow::{Context, Result};

pub fn scan_slots(via: Transport, under_reset: bool) -> Result<()> {
    match via {
        Transport::Probe => {
            let slots = probe::scan_slots(under_reset)?;
            print_slots(&slots);
            Ok(())
        }
        Transport::Uart => {
            let mut client =
                host_uart::Client::open(None).with_context(|| format!("opening uart port"))?;

            let slots = client.scan().context(
                "no answer from the bootloader. make sure it is in the menu (hold B1 at reset)",
            )?;
            print_slots(&slots);
            Ok(())
        }
    }
}
