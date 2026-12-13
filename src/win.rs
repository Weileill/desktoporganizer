//! Small Win32 helpers shared by the CLI, tray and window.

use std::io::Write;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_DWORD, RegCloseKey, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_PublicDesktop, FOLDERID_RoamingAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MessageBoxW, PostMessageW, RegisterWindowMessageW};
use windows::core::{GUID, HSTRING, PCWSTR};

pub const APP_NAME: &str = "Desktop Organizer";
/// Window class of the tray process's hidden message window.
pub const TRAY_CLASS: &str = "DesktopOrganizer.Tray";
/// Window class of the settings window.
pub const GUI_CLASS: &str = "DesktopOrganizer.Window";
const GUI_MUTEX: &str = "Local\\DesktopOrganizer.Window";
const TRAY_MUTEX: &str = "Local\\DesktopOrganizer.Tray";

fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: the returned buffer is freed with CoTaskMemFree as documented.
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

/// `%APPDATA%\DesktopOrganizer`.
pub fn data_dir() -> PathBuf {
    known_folder(&FOLDERID_RoamingAppData)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir)
        .join("DesktopOrganizer")
}

/// The user's and the all-users desktop folders.
pub fn desktop_dirs() -> Vec<PathBuf> {
    [&FOLDERID_Desktop, &FOLDERID_PublicDesktop].into_iter().filter_map(known_folder).filter(|p| p.is_dir()).collect()
}

/// Writes through a temp file so a crash never leaves a half-written file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

pub struct LocalTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millis: u16,
}

impl LocalTime {
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute, self.second)
    }

    pub fn file_stamp(&self) -> String {
        format!("{:04}{:02}{:02}-{:02}{:02}{:02}-{:03}", self.year, self.month, self.day, self.hour, self.minute, self.second, self.millis)
    }
}

pub fn now_local() -> LocalTime {
    // SAFETY: no preconditions.
    let t = unsafe { GetLocalTime() };
    LocalTime { year: t.wYear, month: t.wMonth, day: t.wDay, hour: t.wHour, minute: t.wMinute, second: t.wSecond, millis: t.wMilliseconds }
}

pub fn message_box(text: &str, error: bool) {
    let flags = MB_OK | if error { MB_ICONERROR } else { MB_ICONINFORMATION };
    // SAFETY: valid strings; no owner window.
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP_NAME), flags) };
}

/// Initialises COM as a single-threaded apartment for the current thread (needed by the shell view).
pub struct Com(bool);

impl Com {
    pub fn init() -> Self {
        // SAFETY: balanced by CoUninitialize in Drop when it succeeded (S_OK or S_FALSE).
        let ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
        Com(ok)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: matches a successful CoInitializeEx on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// A named mutex held for the life of the process. `None` if another process already holds it.
pub struct InstanceLock(HANDLE);

impl InstanceLock {
    fn acquire(name: &str) -> Option<Self> {
        // SAFETY: plain mutex creation; the handle is closed in Drop.
        unsafe {
            let h = CreateMutexW(None, true, &HSTRING::from(name)).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(h);
                None
            } else {
                Some(Self(h))
            }
        }
    }

    pub fn window() -> Option<Self> {
        Self::acquire(GUI_MUTEX)
    }

    pub fn tray() -> Option<Self> {
        Self::acquire(TRAY_MUTEX)
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        // SAFETY: we own the handle.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn find_window(class: Option<&str>, title: Option<&str>) -> Option<HWND> {
    let class = class.map(HSTRING::from);
    let title = title.map(HSTRING::from);
    let c = class.as_ref().map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));
    let t = title.as_ref().map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));
    // SAFETY: valid or null string pointers.
    unsafe { FindWindowW(c, t) }.ok()
}

pub fn tray_running() -> bool {
    find_window(Some(TRAY_CLASS), None).is_some()
}

/// A message id shared by all processes of the app.
pub fn registered_message(name: &str) -> u32 {
    // SAFETY: valid string.
    unsafe { RegisterWindowMessageW(&HSTRING::from(name)) }
}

pub fn msg_settings_changed() -> u32 {
    registered_message("DesktopOrganizer.SettingsChanged")
}

pub fn msg_quit() -> u32 {
    registered_message("DesktopOrganizer.Quit")
}

fn post_to_tray(msg: u32) {
    if let Some(hwnd) = find_window(Some(TRAY_CLASS), None) {
        // SAFETY: posting a registered message to a window of ours.
        unsafe {
            let _ = PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(0));
        }
    }
}

/// Tells the tray process (if any) to reload settings.
pub fn notify_tray_settings_changed() {
    post_to_tray(msg_settings_changed());
}

/// Asks the tray process (if any) to exit.
pub fn stop_tray() {
    post_to_tray(msg_quit());
}

/// Whether Windows apps are set to dark mode.
pub fn system_prefers_dark() -> bool {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: reading a DWORD into a correctly sized buffer.
    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            &HSTRING::from("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    }
    .is_ok();
    ok && value == 0
}

/// Starts another instance of this executable.
pub fn spawn_self(args: &[&str]) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    std::process::Command::new(exe).args(args).spawn().map(|_| ())
}

// ---------------------------------------------------------------- start with Windows

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "DesktopOrganizer";

fn open_run_key(access: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Option<HKEY> {
    let mut key = HKEY::default();
    // SAFETY: valid key path and out pointer.
    unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(RUN_KEY), None, access, &mut key) }.is_ok().then_some(key)
}

pub fn startup_enabled() -> bool {
    let Some(key) = open_run_key(KEY_READ) else { return false };
    let mut size = 0u32;
    // SAFETY: size query only.
    let ok = unsafe { RegQueryValueExW(key, &HSTRING::from(RUN_VALUE), None, None, None, Some(&mut size)) }.is_ok();
    // SAFETY: closing the key we opened.
    unsafe {
        let _ = RegCloseKey(key);
    }
    ok && size > 2
}

/// Adds or removes the per-user Run entry (`"<exe>" --tray`).
pub fn set_startup(enabled: bool) -> Result<(), String> {
    let key = open_run_key(KEY_SET_VALUE).ok_or("Cannot open the Run registry key.")?;
    let result = if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let command = format!("\"{}\" --tray", exe.display());
        let wide: Vec<u16> = command.encode_utf16().chain([0]).collect();
        let bytes: Vec<u8> = wide.iter().flat_map(|w| w.to_le_bytes()).collect();
        // SAFETY: REG_SZ data is a NUL-terminated UTF-16 string.
        unsafe { RegSetValueExW(key, &HSTRING::from(RUN_VALUE), None, REG_SZ, Some(&bytes)) }.ok().map_err(|e| e.to_string())
    } else {
        // SAFETY: deleting a value of our own; a missing value is fine.
        let _ = unsafe { RegDeleteValueW(key, &HSTRING::from(RUN_VALUE)) };
        Ok(())
    };
    // SAFETY: closing the key we opened.
    unsafe {
        let _ = RegCloseKey(key);
    }
    result
}

/// Keeps the Run entry pointing at this exe if the user moved it.
pub fn refresh_startup_path() {
    if startup_enabled() {
        let _ = set_startup(true);
    }
}
