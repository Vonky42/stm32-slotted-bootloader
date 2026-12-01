use boot_core::{SLOT_COUNT, Slot};
use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "xtask")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// Build and flash onto the STM32
    Flash {
        #[command(subcommand)]
        target: FlashTarget,
    },
    /// Erase an application slot
    Erase {
        #[arg(long, value_parser = parse_slot)]
        slot: Slot,
    },
    /// Scan the application slots
    Scan {
        /// Scan the application slots under reset if the device is sleeping
        #[arg(long)]
        under_reset: bool,

        /// Whether to perform the scane via probe-rs or UART (Default: UART)
        #[arg(long, value_enum, default_value_t = Transport::Uart)]
        via: Transport,
    },
    /// Make the bootloader boot
    Boot {
        #[arg(long, value_parser = parse_slot)]
        slot: Option<Slot>,
    },
    /// Select a slot in the bootloader's menu
    Select {
        #[arg(long, value_parser = parse_slot)]
        slot: Slot,
    },
}

#[derive(Subcommand)]
pub enum FlashTarget {
    /// Builds and flashes the bootloader via probe-rs
    Bootloader {
        #[command(flatten)]
        build: BuildArgs,

        #[arg(long)]
        log: bool,
    },
    App(FlashApp),
}

#[derive(Args, Debug, Clone)]
pub struct BuildArgs {
    /// Whether to compile with the '--release' flag
    #[arg(long, conflicts_with = "profile")]
    pub release: bool,

    /// Profile
    #[arg(long)]
    pub profile: Option<String>,

    /// Features
    #[arg(long, value_delimiter = ',')]
    pub features: Vec<String>,
}

impl BuildArgs {
    /// Cargo's output directory for the compiled profile
    pub fn profile_dir(&self) -> &str {
        match (&self.profile, &self.release) {
            (Some(p), _) if p == "dev" => "debug",
            (Some(p), _) => p,
            (None, true) => "release",
            (None, false) => "debug",
        }
    }
}

#[derive(Args)]
pub struct FlashApp {
    pub name: String,

    #[arg(long, value_parser = parse_slot)]
    pub slot: Slot,

    #[arg(long, value_enum, default_value_t = Transport::Probe)]
    pub via: Transport,

    #[command(flatten)]
    pub build: BuildArgs,
}

fn parse_slot(s: &str) -> Result<Slot, String> {
    let index: usize = s.parse().map_err(|_| format!("`{s}` is not a number"))?;
    Slot::from_index(index).ok_or_else(|| format!("no slot {index} (0..={})", SLOT_COUNT - 1))
}

#[derive(Clone, ValueEnum)]
pub enum Transport {
    Probe, // Probe-rs
    Uart,  // UART
}
