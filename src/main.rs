use anyhow::Result;
use clap::Parser;

pub(crate) mod cli;
pub(crate) mod config;
pub(crate) mod formatting;

use cli::Command;
use formatting::Levels::Error;

/// Toolchain management powered by virtual environments
#[derive(Parser)]
#[command(name = "TKO!", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command.run() {
        Err(e) => {
            eprintln!("{Error} {e:?}");
            std::process::exit(1);
        }

        _ => {}
    }

    Ok(())
}
