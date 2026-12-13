//! Command-line mode. The exe is a GUI-subsystem program, so it borrows the caller's console, or writes
//! to the pipe/file it was redirected to in the caller console's code page.

use std::path::PathBuf;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Globalization::{CP_UTF8, WideCharToMultiByte};
use windows::Win32::Storage::FileSystem::WriteFile;
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CONSOLE_MODE, FreeConsole, GetConsoleMode, GetConsoleOutputCP, GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE,
    STD_OUTPUT_HANDLE, SetStdHandle, WriteConsoleW,
};

use crate::backup::{self, Snapshot};
use crate::layout::Plan;
use crate::organizer;
use crate::settings::Settings;

pub const USAGE: &str = r"Desktop Organizer - arranges Windows desktop icons.

Usage:
  DesktopOrganizer                      Open the settings window
  DesktopOrganizer --tray               Run in the notification area
  DesktopOrganizer arrange [options]    Arrange icons now
      --dry-run                         Show the plan without moving anything
      --no-backup                       Do not save the current layout first
      --settings <file>                 Use this settings file instead of the default
  DesktopOrganizer undo                 Restore the most recent backup (repeat to go further back)
  DesktopOrganizer restore [file]       Restore a backup file (default: the most recent)
  DesktopOrganizer list                 List desktop icons and their positions

Settings: %APPDATA%\DesktopOrganizer\settings.json
Backups:  %APPDATA%\DesktopOrganizer\backups\";

struct Console {
    code_page: u32,
}

impl Console {
    fn attach() -> Self {
        // SAFETY: console API calls with valid handles; std handles are restored if attaching replaced them.
        unsafe {
            let out = GetStdHandle(STD_OUTPUT_HANDLE).unwrap_or_default();
            let err = GetStdHandle(STD_ERROR_HANDLE).unwrap_or_default();
            let redirected = !out.is_invalid() && !out.0.is_null() && !is_console(out);
            let mut code_page = CP_UTF8;
            if AttachConsole(ATTACH_PARENT_PROCESS).is_ok() && redirected {
                code_page = GetConsoleOutputCP();
                let _ = FreeConsole();
                let _ = SetStdHandle(STD_OUTPUT_HANDLE, out);
                let _ = SetStdHandle(STD_ERROR_HANDLE, err);
            }
            Self { code_page }
        }
    }

    fn write(&self, which: STD_HANDLE, text: &str) {
        // SAFETY: writing a buffer we own to a std handle.
        unsafe {
            let Ok(h) = GetStdHandle(which) else { return };
            if h.is_invalid() || h.0.is_null() {
                return;
            }
            let line = format!("{text}\r\n");
            if is_console(h) {
                let wide: Vec<u16> = line.encode_utf16().collect();
                let _ = WriteConsoleW(h, &wide, None, None);
            } else {
                let bytes = encode(&line, self.code_page);
                let _ = WriteFile(h, Some(&bytes), None, None);
            }
        }
    }

    fn out(&self, text: impl AsRef<str>) {
        self.write(STD_OUTPUT_HANDLE, text.as_ref());
    }

    fn err(&self, text: impl AsRef<str>) {
        self.write(STD_ERROR_HANDLE, text.as_ref());
    }
}

fn is_console(h: HANDLE) -> bool {
    let mut mode = CONSOLE_MODE::default();
    // SAFETY: query only.
    unsafe { GetConsoleMode(h, &mut mode) }.is_ok()
}

fn encode(text: &str, code_page: u32) -> Vec<u8> {
    if code_page == CP_UTF8 || code_page == 0 {
        return text.as_bytes().to_vec();
    }
    let wide: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: two-pass conversion into a buffer of the reported size.
    unsafe {
        let n = WideCharToMultiByte(code_page, 0, &wide, None, None, None);
        if n <= 0 {
            return text.as_bytes().to_vec();
        }
        let mut buf = vec![0u8; n as usize];
        WideCharToMultiByte(code_page, 0, &wide, Some(&mut buf), None, None);
        buf
    }
}

fn option_value(args: &[String], name: &str) -> Option<String> {
    let i = args.iter().position(|a| a.eq_ignore_ascii_case(name))?;
    args.get(i + 1).cloned()
}

pub fn run(args: &[String]) -> i32 {
    let console = Console::attach();
    let _com = crate::win::Com::init();
    let result = match args[0].to_lowercase().as_str() {
        "arrange" => {
            let path = option_value(args, "--settings").map(PathBuf::from).unwrap_or_else(Settings::default_path);
            Settings::load(&path).and_then(|s| arrange(&console, &s, args.iter().any(|a| a == "--dry-run"), !args.iter().any(|a| a == "--no-backup")))
        }
        "restore" => restore(&console, args.iter().skip(1).find(|a| !a.starts_with("--")).map(PathBuf::from)),
        "undo" => match organizer::undo() {
            Ok(Some(n)) => {
                console.out(format!("Restored {n} icons from the latest backup."));
                Ok(())
            }
            Ok(None) => Err("No backup found.".into()),
            Err(e) => Err(e),
        },
        "list" => list(&console),
        "help" | "--help" | "-h" | "/?" => {
            console.out(USAGE);
            Ok(())
        }
        other => {
            console.err(format!("Unknown command: {other}\n"));
            console.out(USAGE);
            return 2;
        }
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            console.err(format!("Error: {e}"));
            1
        }
    }
}

fn arrange(console: &Console, settings: &Settings, dry_run: bool, backup: bool) -> Result<(), String> {
    if dry_run {
        print_plan(console, &organizer::DesktopState::read()?.plan(settings));
        return Ok(());
    }
    let r = organizer::arrange(settings, backup)?;
    print_plan(console, &r.plan);
    if r.auto_arrange_turned_off {
        console.out("Note: Explorer's \"Auto arrange icons\" was turned off so icons can be positioned.");
    }
    console.out(format!("Moved {} icons.", r.moved));
    if r.misplaced > 0 {
        console.out(format!("Warning: {} icons did not land where planned.", r.misplaced));
    }
    if let Some(b) = r.backup {
        console.out(format!("Previous layout saved to {} (run 'DesktopOrganizer undo' to restore).", b.display()));
    }
    Ok(())
}

fn restore(console: &Console, path: Option<PathBuf>) -> Result<(), String> {
    let path = path.or_else(backup::latest).filter(|p| p.is_file()).ok_or("No backup found.")?;
    let n = organizer::restore(&Snapshot::load(&path)?)?;
    console.out(format!("Restored {n} icons from {}.", path.display()));
    Ok(())
}

fn list(console: &Console) -> Result<(), String> {
    let state = organizer::DesktopState::read()?;
    console.out(format!(
        "# cell {}x{}, auto-arrange {}, align-to-grid {}",
        state.cell.0,
        state.cell.1,
        if state.folder_flags & crate::shell::AUTO_ARRANGE != 0 { "on" } else { "off" },
        if state.snap_to_grid() { "on" } else { "off" }
    ));
    let mut items = state.items;
    items.sort_by_key(|i| (i.position.x, i.position.y));
    for i in items {
        console.out(format!("{:6} {:6}  {:<6}  {}", i.position.x, i.position.y, format!("{:?}", i.kind), i.name));
    }
    Ok(())
}

fn print_plan(console: &Console, plan: &Plan) {
    console.out(format!("Work area {}x{}, cell {}x{}, grid {}x{}", plan.area.w, plan.area.h, plan.cell.0, plan.cell.1, plan.columns, plan.rows));
    for g in &plan.groups {
        console.out(format!("  {:<5}  {:<10} {:4} items", g.side.to_string(), g.name, g.items.len()));
    }
    if plan.compacted {
        console.out("Note: groups were packed together to fit the screen.");
    }
    if plan.overflow {
        console.out("Warning: not all icons fit on the screen; some are placed off-screen. Try smaller icons.");
    }
}
