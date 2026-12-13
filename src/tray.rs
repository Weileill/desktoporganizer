//! `--tray` mode: a notification-area icon and the desktop watcher, in plain Win32.
//!
//! No GUI toolkit is loaded here, so the long-running part of the app stays at a few MB. "Open" starts
//! the settings window as a separate process that exits (and frees everything) when closed.

use std::cell::RefCell;

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR};

use crate::i18n::t;
use crate::settings::Settings;
use crate::{organizer, win};

const WM_TRAY: u32 = WM_APP + 1;
const TIMER_WATCH: usize = 1;
const ICON_ID: u32 = 1;

const CMD_OPEN: usize = 1;
const CMD_ARRANGE: usize = 2;
const CMD_UNDO: usize = 3;
const CMD_WATCH: usize = 4;
const CMD_STARTUP: usize = 5;
const CMD_EXIT: usize = 6;

struct Tray {
    hwnd: HWND,
    settings: Settings,
    watch_handles: Vec<HANDLE>,
    msg_settings: u32,
    msg_quit: u32,
    msg_taskbar_created: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

/// Short, non-reentrant access to the tray state. Never hold it across calls that pump messages
/// (menus, shell COM calls); a nested call simply gets `None`.
fn with_tray<R>(f: impl FnOnce(&mut Tray) -> R) -> Option<R> {
    TRAY.with(|t| t.try_borrow_mut().ok().and_then(|mut t| t.as_mut().map(f)))
}

fn current_settings() -> Settings {
    with_tray(|t| t.settings.clone()).unwrap_or_default()
}

fn notify(text: &str, warning: bool) {
    with_tray(|t| t.notify(text, warning));
}

fn load_settings() -> Settings {
    Settings::load(&Settings::default_path()).unwrap_or_default()
}

pub fn run() -> i32 {
    let Some(_lock) = win::InstanceLock::tray() else { return 0 };
    let _com = win::Com::init();
    let settings = load_settings();
    crate::i18n::set_language(&settings.language);
    win::refresh_startup_path();

    // SAFETY: standard window class registration and creation; the window lives until WM_QUIT.
    let hwnd = unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let class = HSTRING::from(win::TRAY_CLASS);
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: instance.into(), lpszClassName: PCWSTR(class.as_ptr()), ..Default::default() };
        RegisterClassW(&wc);
        // A hidden top-level window (not message-only) so it receives the TaskbarCreated broadcast.
        match CreateWindowExW(Default::default(), &class, &class, WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(instance.into()), None) {
            Ok(h) => h,
            Err(_) => return 1,
        }
    };

    TRAY.with(|t| {
        *t.borrow_mut() = Some(Tray {
            hwnd,
            settings,
            watch_handles: Vec::new(),
            msg_settings: win::msg_settings_changed(),
            msg_quit: win::msg_quit(),
            msg_taskbar_created: win::registered_message("TaskbarCreated"),
        })
    });
    with_tray(|t| {
        t.add_icon();
        t.arm_watcher();
    });

    message_loop();

    with_tray(|t| {
        t.disarm_watcher();
        t.remove_icon();
    });
    0
}

/// Pumps window messages while also waiting on the folder change handles.
fn message_loop() {
    loop {
        let handles = with_tray(|t| t.watch_handles.clone()).unwrap_or_default();
        // SAFETY: handles stay open until disarm_watcher, which only runs on this thread between waits.
        let r = unsafe { MsgWaitForMultipleObjects((!handles.is_empty()).then_some(&handles[..]), false, u32::MAX, QS_ALLINPUT) };
        let index = r.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
        if index < handles.len() {
            // SAFETY: re-arm the signalled notification handle.
            unsafe {
                let _ = FindNextChangeNotification(handles[index]);
            }
            with_tray(|t| t.restart_watch_timer());
            continue;
        }
        let mut msg = MSG::default();
        // SAFETY: standard message pump.
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn wide<const N: usize>(text: &str) -> [u16; N] {
    let mut out = [0u16; N];
    for (dst, src) in out.iter_mut().take(N - 1).zip(text.encode_utf16()) {
        *dst = src;
    }
    out
}

impl Tray {
    fn icon_data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.hwnd, uID: ICON_ID, ..Default::default() }
    }

    fn add_icon(&self) {
        let mut nid = self.icon_data();
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        // SAFETY: resource id 1 is the app icon embedded by build.rs.
        nid.hIcon = unsafe {
            let instance = GetModuleHandleW(None).unwrap_or_default();
            LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default()
        };
        nid.szTip = wide(win::APP_NAME);
        // SAFETY: fully initialised struct.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);
        }
    }

    fn remove_icon(&self) {
        let nid = self.icon_data();
        // SAFETY: fully initialised struct.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    fn notify(&self, text: &str, warning: bool) {
        let mut nid = self.icon_data();
        nid.uFlags = NIF_INFO;
        nid.szInfo = wide(text);
        nid.szInfoTitle = wide(win::APP_NAME);
        nid.dwInfoFlags = if warning { NIIF_WARNING } else { NIIF_INFO };
        // SAFETY: fully initialised struct.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn arm_watcher(&mut self) {
        self.disarm_watcher();
        if !self.settings.watch_desktop {
            return;
        }
        for dir in win::desktop_dirs() {
            // SAFETY: valid path; handle closed in disarm_watcher.
            if let Ok(h) =
                unsafe { FindFirstChangeNotificationW(&HSTRING::from(dir.as_os_str()), false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME) }
            {
                self.watch_handles.push(h);
            }
        }
    }

    fn disarm_watcher(&mut self) {
        for h in self.watch_handles.drain(..) {
            // SAFETY: handles from FindFirstChangeNotificationW.
            unsafe {
                let _ = FindCloseChangeNotification(h);
            }
        }
        // SAFETY: killing a timer that may not exist is harmless.
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TIMER_WATCH);
        }
    }

    /// (Re)starts the quiet-period countdown after a desktop change.
    fn restart_watch_timer(&self) {
        // SAFETY: timer on our own window.
        unsafe { SetTimer(Some(self.hwnd), TIMER_WATCH, self.settings.watch_delay_seconds.max(1) * 1000, None) };
    }

    fn reload_settings(&mut self) {
        self.settings = load_settings();
        crate::i18n::set_language(&self.settings.language);
        self.arm_watcher();
    }
}

fn on_watch_timer() {
    let Some((hwnd, settings)) = with_tray(|t| (t.hwnd, t.settings.clone())) else { return };
    // SAFETY: timer on our own window.
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_WATCH);
    }
    if !settings.watch_desktop {
        return;
    }
    // Arranging during an in-place rename would cancel the user's edit; wait for another quiet period.
    if organizer::is_user_renaming() {
        with_tray(|t| t.restart_watch_timer());
        return;
    }
    if let Err(e) = organizer::arrange(&settings, false) {
        notify(&format!("{}{e}", t("Automatic arrange failed: ", "自動整理失敗：")), true);
    }
}

fn show_menu() {
    let Some((hwnd, watching)) = with_tray(|t| (t.hwnd, t.settings.watch_desktop)) else { return };
    // SAFETY: menu created, shown and destroyed here; no tray state is borrowed while it is open.
    let cmd = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let item = |id: usize, text: &str, flags: MENU_ITEM_FLAGS| {
            let _ = AppendMenuW(menu, MF_STRING | flags, id, &HSTRING::from(text));
        };
        item(CMD_OPEN, t("Open Desktop Organizer", "開啟桌面整理器"), MENU_ITEM_FLAGS(0));
        item(CMD_ARRANGE, t("Arrange now", "立即整理"), MENU_ITEM_FLAGS(0));
        item(CMD_UNDO, t("Undo", "復原"), MENU_ITEM_FLAGS(0));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        item(CMD_WATCH, t("Re-arrange automatically", "自動重新整理"), if watching { MF_CHECKED } else { MF_UNCHECKED });
        item(CMD_STARTUP, t("Start with Windows", "開機時啟動"), if win::startup_enabled() { MF_CHECKED } else { MF_UNCHECKED });
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        item(CMD_EXIT, t("Exit", "結束"), MENU_ITEM_FLAGS(0));
        let _ = SetMenuDefaultItem(menu, CMD_OPEN as u32, 0);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, pt.x, pt.y, None, hwnd, None);
        let _ = DestroyMenu(menu);
        cmd.0 as usize
    };
    command(cmd);
}

fn command(cmd: usize) {
    match cmd {
        CMD_OPEN => open_window(),
        CMD_ARRANGE => match organizer::arrange(&current_settings(), true) {
            Ok(r) => notify(&r.summary(), false),
            Err(e) => notify(&e, true),
        },
        CMD_UNDO => match organizer::undo() {
            Ok(Some(n)) => notify(&format!("{} ({n})", t("Restored the previous layout.", "已還原上一次的排列。")), false),
            Ok(None) => notify(t("There is no saved layout to restore.", "沒有可還原的備份。"), false),
            Err(e) => notify(&e, true),
        },
        CMD_WATCH => {
            let mut settings = load_settings();
            settings.watch_desktop = !current_settings().watch_desktop;
            if let Err(e) = settings.save(&Settings::default_path()) {
                notify(&e, true);
            }
            with_tray(|t| t.reload_settings());
        }
        CMD_STARTUP => {
            if let Err(e) = win::set_startup(!win::startup_enabled()) {
                notify(&e, true);
            }
        }
        CMD_EXIT => {
            // SAFETY: ends the message loop.
            unsafe { PostQuitMessage(0) };
        }
        _ => {}
    }
}
/// Brings the settings window forward, or starts it.
pub fn open_window() {
    if let Some(hwnd) = win::find_window(Some(win::GUI_CLASS), None) {
        // SAFETY: activating an existing top-level window.
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    } else {
        let _ = win::spawn_self(&[]);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            match lparam.0 as u32 {
                WM_LBUTTONDBLCLK => open_window(),
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_WATCH => {
            on_watch_timer();
            LRESULT(0)
        }
        _ => {
            let (settings_msg, quit_msg, taskbar_msg) = with_tray(|t| (t.msg_settings, t.msg_quit, t.msg_taskbar_created)).unwrap_or((0, 0, 0));
            if msg != 0 && msg == quit_msg {
                // SAFETY: ends the message loop.
                unsafe { PostQuitMessage(0) };
                LRESULT(0)
            } else if msg != 0 && msg == settings_msg {
                with_tray(|t| t.reload_settings());
                LRESULT(0)
            } else if msg != 0 && msg == taskbar_msg {
                with_tray(|t| t.add_icon()); // Explorer restarted
                LRESULT(0)
            } else {
                // SAFETY: default handling.
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
        }
    }
}
