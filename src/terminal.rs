use std::io;

use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

pub(crate) struct TerminalGuard {}

impl TerminalGuard {
    pub(crate) fn init() -> io::Result<Self> {
        let stdout = io::stdout();

        enable_raw_mode()?;

        let guard = Self {};

        execute!(&stdout, EnterAlternateScreen)?;

        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let stdout = io::stdout();

        let _ = execute!(&stdout, LeaveAlternateScreen);

        let _ = disable_raw_mode();
    }
}
