use crate::cli::Transport;
use crate::print::print_slots;
use anyhow::{Context, Result};
use host_probe;
use std::time::Duration;

pub fn scan_slots(via: Transport, under_reset: bool) -> Result<()> {
    match via {
        Transport::Probe => {
            let slots = host_probe::scan_slots(under_reset)?;
            print_slots(&slots);
            Ok(())
        }
        Transport::Uart => {
            // Note: automatically picks the first available ST-LINK port
            let port = host_uart::find_port()?
                .context("no ST-LINK serial port found. Is the board connected?")?;
            let mut client =
                host_uart::Client::open(&port).with_context(|| format!("opening {port}"))?;

            let slots = client.scan(Duration::from_millis(1000)).context(
                "no answer from the bootloader. make sure it is in the menu (hold B1 at reset)",
            )?;
            print_slots(&slots);
            Ok(())
        }
    }
}
