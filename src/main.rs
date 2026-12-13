#![windows_subsystem = "windows"]
//! Desktop Organizer: arranges Windows desktop icons into a tidy, configurable layout.
//!
//! One executable, three modes:
//! - no arguments: the settings window (exits when closed),
//! - `--tray`: the notification-area icon and desktop watcher (plain Win32, a few MB),
//! - anything else: the command line (`arrange`, `undo`, `restore`, `list`, `help`).

mod backup;
mod cli;
mod gui;
mod i18n;
mod layout;
mod monitors;
mod organizer;
mod settings;
mod shell;
mod tray;
mod win;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first() {
        None => gui::run(),
        Some(a) if a.eq_ignore_ascii_case("--tray") => tray::run(),
        Some(_) => cli::run(&args),
    };
    std::process::exit(code);
}
