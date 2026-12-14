//! The Explorer desktop's folder view, through the documented shell COM interfaces:
//! `IShellWindows::FindWindowSW` → `IShellBrowser` → `IFolderView2`. Use on a COM STA thread.

use std::collections::HashMap;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, IServiceProvider};
use windows::Win32::System::SystemServices::{SFGAO_FILESYSTEM, SFGAO_FLAGS};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Controls::{LVA_SNAPTOGRID, LVM_ARRANGE, LVM_GETEDITCONTROL};
use windows::Win32::UI::Shell::Common::{ITEMIDLIST, STRRET};
use windows::Win32::UI::Shell::{
    CSIDL_DESKTOP, FWF_AUTOARRANGE, FWF_SNAPTOGRID, IFolderView2, IShellBrowser, IShellFolder, IShellWindows, SHGDN_FORPARSING, SHGDN_INFOLDER, SHGDN_NORMAL,
    SHGDNF, SID_STopLevelBrowser, SVGIO_ALLVIEW, SVSI_POSITIONITEM, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows, StrRetToStrW,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, SendMessageW};
use windows::core::{Interface, PWSTR, w};

use crate::layout::{DesktopItem, ItemKind, Point, Rect};

pub const AUTO_ARRANGE: u32 = FWF_AUTOARRANGE.0 as u32;
pub const SNAP_TO_GRID: u32 = FWF_SNAPTOGRID.0 as u32;

pub struct DesktopView {
    view: IFolderView2,
    folder: IShellFolder,
    list_view: HWND,
}

/// Owns a child pidl returned by `IFolderView::Item`.
struct Pidl(*mut ITEMIDLIST);

impl Drop for Pidl {
    fn drop(&mut self) {
        // SAFETY: pidls from IFolderView::Item are allocated with CoTaskMemAlloc.
        unsafe { CoTaskMemFree(Some(self.0 as *const _)) };
    }
}

fn err(e: windows::core::Error) -> String {
    e.message()
}

impl DesktopView {
    pub fn open() -> Result<Self, String> {
        // SAFETY: standard COM calls; every returned interface is reference counted by the bindings.
        unsafe {
            let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).map_err(err)?;
            let loc = VARIANT::from(CSIDL_DESKTOP as i32);
            let root = VARIANT::default();
            let mut hwnd = 0i32;
            let disp = windows
                .FindWindowSW(&loc, &root, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)
                .map_err(|_| "Explorer's desktop window was not found. Is explorer.exe running?".to_string())?;
            let provider: IServiceProvider = disp.cast().map_err(err)?;
            let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser).map_err(err)?;
            let shell_view = browser.QueryActiveShellView().map_err(err)?;
            let view: IFolderView2 = shell_view.cast().map_err(err)?;
            let folder: IShellFolder = view.GetFolder().map_err(err)?;
            let def_view = shell_view.GetWindow().map_err(err)?;
            let list_view = FindWindowExW(Some(def_view), None, w!("SysListView32"), None).map_err(|_| "Desktop list view not found.".to_string())?;
            Ok(Self { view, folder, list_view })
        }
    }

    /// Grid cell size Explorer uses for the current icon size.
    pub fn spacing(&self) -> (i32, i32) {
        let mut pt = POINT::default();
        // SAFETY: valid out pointer.
        let _ = unsafe { self.view.GetSpacing(&mut pt) };
        (pt.x, pt.y)
    }

    pub fn folder_flags(&self) -> u32 {
        // SAFETY: simple getter.
        unsafe { self.view.GetCurrentFolderFlags() }.unwrap_or(0)
    }

    pub fn auto_arrange(&self) -> bool {
        self.folder_flags() & AUTO_ARRANGE != 0
    }

    pub fn set_flag(&self, flag: u32, on: bool) -> Result<(), String> {
        // SAFETY: simple setter.
        unsafe { self.view.SetCurrentFolderFlags(flag, if on { flag } else { 0 }) }.map_err(err)
    }

    /// Moves every icon onto Explorer's grid now, as Explorer would on its next refresh.
    pub fn snap_icons(&self) {
        // SAFETY: LVM_ARRANGE takes a flag value and no pointers.
        unsafe { SendMessageW(self.list_view, LVM_ARRANGE, Some(WPARAM(LVA_SNAPTOGRID as usize)), Some(LPARAM(0))) };
    }

    /// True while an in-place rename box is open on the desktop.
    pub fn is_renaming(&self) -> bool {
        // SAFETY: LVM_GETEDITCONTROL takes no parameters and returns an HWND or 0.
        unsafe { SendMessageW(self.list_view, LVM_GETEDITCONTROL, Some(WPARAM(0)), Some(LPARAM(0))) }.0 != 0
    }

    /// Work areas of all monitors in list-view coordinates, primary first.
    pub fn work_areas(&self) -> Vec<Rect> {
        crate::monitors::work_areas()
            .into_iter()
            .map(|r| {
                let mut tl = POINT { x: r.x, y: r.y };
                // SAFETY: valid window and point.
                let _ = unsafe { ScreenToClient(self.list_view, &mut tl) };
                Rect::new(tl.x, tl.y, r.w, r.h)
            })
            .collect()
    }

    fn pidls(&self) -> Vec<Pidl> {
        // SAFETY: indices come from ItemCount; each pidl is owned by the returned guard.
        unsafe {
            let count = self.view.ItemCount(SVGIO_ALLVIEW).unwrap_or(0);
            (0..count).filter_map(|i| self.view.Item(i).ok().map(Pidl)).collect()
        }
    }

    fn name(&self, pidl: &Pidl, flags: SHGDNF) -> Option<String> {
        // SAFETY: STRRET is filled by the folder and converted (and freed) by StrRetToStrW.
        unsafe {
            let mut strret = STRRET::default();
            self.folder.GetDisplayNameOf(pidl.0, flags, &mut strret).ok()?;
            let mut out = PWSTR::null();
            StrRetToStrW(&mut strret, Some(pidl.0), &mut out).ok()?;
            let s = out.to_string().ok();
            CoTaskMemFree(Some(out.0 as *const _));
            s
        }
    }

    pub fn read_items(&self) -> Vec<DesktopItem> {
        self.pidls().iter().filter_map(|p| self.describe(p)).collect()
    }

    fn describe(&self, pidl: &Pidl) -> Option<DesktopItem> {
        let key = self.name(pidl, SHGDN_FORPARSING)?;
        let name = self.name(pidl, SHGDNF(SHGDN_NORMAL.0 | SHGDN_INFOLDER.0)).unwrap_or_else(|| key.clone());
        let mut attrs = SFGAO_FILESYSTEM.0;
        // SAFETY: one valid child pidl; attrs is an in/out mask.
        let position = unsafe {
            let _ = self.folder.GetAttributesOf(&[pidl.0 as *const _], &mut attrs);
            self.view.GetItemPosition(pidl.0).unwrap_or_default()
        };
        let mut item = DesktopItem {
            key,
            name,
            extension: String::new(),
            kind: ItemKind::System,
            size: 0,
            modified: 0,
            created: 0,
            position: Point::new(position.x, position.y),
        };
        let file_system = SFGAO_FLAGS(attrs).contains(SFGAO_FILESYSTEM) && !item.key.starts_with("::");
        if !file_system {
            return Some(item);
        }
        let meta = std::fs::metadata(&item.key).ok();
        let secs =
            |t: std::io::Result<std::time::SystemTime>| t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
        if let Some(m) = &meta {
            item.modified = secs(m.modified());
            item.created = secs(m.created());
        }
        if meta.as_ref().is_some_and(|m| m.is_dir()) {
            item.kind = ItemKind::Folder;
        } else {
            item.kind = ItemKind::File;
            item.extension = std::path::Path::new(&item.key).extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
            item.size = meta.map_or(0, |m| m.len());
        }
        Some(item)
    }

    /// Moves the items named by key. Unknown keys are ignored. Returns how many moved.
    pub fn set_positions(&self, positions: &[(String, Point)]) -> Result<usize, String> {
        let wanted: HashMap<String, Point> = positions.iter().map(|(k, p)| (k.to_lowercase(), *p)).collect();
        let pidls = self.pidls();
        let mut apidl = Vec::new();
        let mut points = Vec::new();
        for p in &pidls {
            if let Some(pos) = self.name(p, SHGDN_FORPARSING).and_then(|k| wanted.get(&k.to_lowercase())) {
                apidl.push(p.0 as *const ITEMIDLIST);
                points.push(POINT { x: pos.x, y: pos.y });
            }
        }
        if !apidl.is_empty() {
            // SAFETY: arrays of equal length; pidls stay alive until `pidls` drops below.
            unsafe { self.view.SelectAndPositionItems(apidl.len() as u32, apidl.as_ptr(), Some(points.as_ptr()), SVSI_POSITIONITEM.0 as u32) }.map_err(err)?;
        }
        Ok(apidl.len())
    }
}
