#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod session;
mod view;

use slint::ComponentHandle;
use std::path::PathBuf;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = Workbench::new()?;
    let mut session = session::Session::default();
    if let Some(path) = std::env::args_os().nth(1)
        && let Err(error) = session.open(PathBuf::from(path))
    {
        session.status = error;
    }
    view::connect(&ui, session);
    ui.run()
}
