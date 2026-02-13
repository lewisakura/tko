use std::fmt;

use console::{StyledObject, style};

pub enum Levels {
    Success,
    Error,
    Warning,
    Important,
}

impl fmt::Display for Levels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level_prefix = match self {
            Self::Success => style("success:").green().bold(),
            Self::Error => style("error:").red().bold(),
            Self::Warning => style("warning:").yellow().bold(),
            Self::Important => style("note:").blue().bold(),
        };

        write!(f, "{}", level_prefix)
    }
}

pub fn hint(text: &str) -> StyledObject<&str> {
    style(text).black().bright().italic()
}
