#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(windows)]
mod canvas;
#[cfg(windows)]
mod designer;
#[cfg(windows)]
mod form_dialog;
#[cfg(windows)]
mod native;

#[cfg(windows)]
mod ids {
    include!(concat!(env!("OUT_DIR"), "/ids.rs"));
}

#[cfg(windows)]
fn main() {
    designer::run(std::env::args_os().nth(1).map(std::path::PathBuf::from));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The RadRust designer currently runs on Windows. The radrust CLI is portable.");
    std::process::exit(1);
}
