use std::env;

use anyhow::{Context, Result};
use clap::Parser;

use super::CliCommand;

/// Runs a tool within the current virtual environment.
#[derive(Parser)]
#[clap(visible_aliases = ["x", "run"])]
pub struct Command {
    /// The command line to run within the virtual environment.
    #[arg(trailing_var_arg = true)]
    cli: Vec<String>,
}

impl CliCommand for Command {
    fn run(self) -> Result<()> {
        let cmd = self.cli.first().expect("no first argument?");

        let mut command = std::process::Command::new(cmd);

        for arg in self.cli.iter().skip(1) {
            command.arg(arg);
        }

        if let None = env::var_os("TKO_ENV") {
        	let venv_bin = env::current_dir()?.join("tko/.bin");
        
         	let path = env::var_os("PATH").expect("no path");
         
         	let mut paths = env::split_paths(&path).collect::<Vec<_>>();
            paths.push(venv_bin);
            let new_path = env::join_paths(paths)?;
         
            command.env("TKO_ENV", env::current_dir()?);
            command.env("PATH", new_path);
        }
        
        let status = command.status().context("Command failed to start")?;

        std::process::exit(status.code().unwrap_or(1));
    }
}
