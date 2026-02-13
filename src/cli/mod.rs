use anyhow::Result;
use clap::Subcommand;

mod execute;
mod init;

pub trait CliCommand {
    fn run(self) -> Result<()>;
}

#[derive(Subcommand)]
pub enum Command {
    Init(init::Command),
    Execute(execute::Command),
}

impl Command {
    pub fn run(self) -> Result<()> {
        match self {
            Self::Init(cmd) => cmd.run(),
            Self::Execute(cmd) => cmd.run(),
        }
    }
}
