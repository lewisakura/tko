use std::{env, fs, path::PathBuf, io::Write};

use anyhow::{Result, bail};
use clap::Parser;
use include_dir::{Dir, include_dir};

use crate::formatting::Levels::Success;

use super::CliCommand;

const SCRIPTS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/include/scripts");

#[derive(clap::ValueEnum, strum_macros::Display, Clone)]
#[clap(rename_all = "lowercase")]
pub enum Shell {
    PowerShell,
}

/// Initializes a new virtual environment in the current folder.
#[derive(Parser)]
pub struct Command {
    /// The shell that the virtual environment will be configured for.
    shell: Shell,
}

impl CliCommand for Command {
    fn run(self) -> Result<()> {
        if let Some(_) = env::var_os("TKO_ENV") {
            bail!(
                "Can't init a virtual environment whilst in a virtual environment! Deactivate your environment first and try again!"
            );
        }

        let path = PathBuf::from("./tko");

        if path.exists() {
            // it's safe to clean and rebuild this
            fs::remove_dir_all(&path)?;
        }

        fs::create_dir_all(&path)?;

        // TODO: get the relevant shell that we should extract scripts for automatically in future
        let shell_scripts = SCRIPTS
            .get_dir(self.shell.to_string())
            .expect("shell scripts not found in binary");

        for entry in shell_scripts.entries().iter() {
            let script_path = path.join(
                entry
                    .path()
                    .file_name()
                    .expect("couldn't get name of script"),
            );

            fs::write(
                script_path,
                entry
                    .as_file()
                    .expect("shell script isn't a file?")
                    .contents(),
            )?;
        }

        fs::create_dir_all(&path.join(".bin"))?;

        // we put a copy of tko itself into the venv's bin folder so that there's a fixed version of tko in use
        let our_executable = env::current_exe()?;

        fs::copy(
            &our_executable,
            path.join(".bin").join(
                &our_executable
                    .file_name()
                    .expect("couldn't resolve tko file name"),
            ),
        )?;
        
        // make sure that the environment is never committed to git
        fs::write(&path.join(".gitignore"), "*")?;

        print!("{Success} TKO! has now set up your virtual environment. ");
        match self.shell {
            Shell::PowerShell => {
                println!("To activate the virtual environment, run `tko/activate`.");
            }
        }

        Ok(())
    }
}
