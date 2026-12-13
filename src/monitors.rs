//! Monitor work areas (screen minus taskbar) in physical screen pixels; the app is per-monitor DPI aware.

use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
use windows::core::BOOL;

use crate::layout::Rect;

/// Work areas, primary monitor first, then the others left to right.
pub fn work_areas() -> Vec<Rect> {
    let mut found: Vec<(bool, Rect)> = Vec::new();

    unsafe extern "system" fn visit(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        // SAFETY: `data` is the &mut Vec passed below, alive for the duration of EnumDisplayMonitors.
        let found = unsafe { &mut *(data.0 as *mut Vec<(bool, Rect)>) };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: valid monitor handle and correctly sized struct.
        if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            let r = info.rcWork;
            found.push((info.dwFlags & MONITORINFOF_PRIMARY != 0, Rect::new(r.left, r.top, r.right - r.left, r.bottom - r.top)));
        }
        BOOL(1)
    }

    // SAFETY: the callback only touches `found` through the pointer we pass.
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(visit), LPARAM(&mut found as *mut _ as isize));
    }
    found.sort_by_key(|(primary, r)| (!primary, r.x, r.y));
    found.into_iter().map(|(_, r)| r).collect()
}
