<p align="center">
  <img src="docs/icon.png" width="96" alt="Desktop Organizer icon">
</p>

<h1 align="center">Desktop Organizer</h1>

<p align="center">
  Tidy your Windows desktop in one click: folders on one side, files on the other, grouped by type, sorted by name, extension, size or date, and re-arranged automatically when something new lands on your desktop.
</p>

<p align="center">
  <a href="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml"><img src="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Weileill/desktoporganizer/releases/latest"><img src="https://img.shields.io/github/v/release/Weileill/desktoporganizer" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Weileill/desktoporganizer" alt="MIT License"></a>
</p>

<p align="center"><a href="README.md">繁體中文</a> · <b>English</b></p>

<p align="center"><img src="docs/screenshot-en.png" width="860" alt="Desktop Organizer: navigation on the left, settings in the middle, live preview coloured by file type on the right"></p>

---

## Features

- **Two sides**: folders (and system icons such as This PC and Recycle Bin) on one side, files on the other. Put both on the same side, or send a single category to the other side.
- **Grouped by type**: shortcuts, documents, images, videos, audio, archives, code, programs… Each group starts a new column, with optional empty columns in between. Categories, extensions, colours and order are all editable in the window.
- **Sorting**: name (the same natural order as File Explorer, `file2` before `file10`), extension, size, date modified or date created, ascending or descending.
- **Colour-coded live preview**: a miniature of the target monitor with every icon where it will land, **coloured by file type**. Extensions in the same category get distinct shades of the category's colour (`.pdf`, `.docx` and `.xlsx` are all purple-ish but tell apart), or switch to one colour per category. Hover an icon to see its name, category and size; click a legend chip to change a colour.
- **Undo**: the current layout is saved before every arrange. Undo repeatedly (the latest 20 are kept) or restore any backup from the Backups page.
- **Automatic arranging**: a small notification-area process re-arranges when items are added or removed, and waits while you are renaming an icon. It uses about 2 MB of private memory.
- **Appearance**: light, dark or system theme, accent colour, UI size (80–160%), English or Traditional Chinese.
- **Start with Windows**, **monitor selection** and a **command line** (works with Task Scheduler).
- **Moves icons only**: files are never moved, renamed or deleted.
- **One self-contained exe**: written in Rust, about 5 MB, runs on Windows 10/11 with nothing to install. No GPU needed, so it also works over Remote Desktop and in virtual machines.

<p align="center"><img src="docs/screenshot-categories-en.png" width="860" alt="Categories page: each category has a colour, name, side and removable extension tags"></p>

## Download and install

**Requirements**: Windows 10 or 11, 64-bit.

### Option 1: PowerShell install script (recommended, no SmartScreen prompt)

```powershell
irm https://raw.githubusercontent.com/Weileill/desktoporganizer/main/install.ps1 | iex
```

The script downloads the latest release, **checks its SHA-256**, installs it to `%LOCALAPPDATA%\Programs\DesktopOrganizer` and adds a Start menu shortcut. No administrator rights needed. To uninstall, download [`install.ps1`](install.ps1) and run `.\install.ps1 -Uninstall`.

### Option 2: Scoop

```powershell
scoop bucket add desktoporganizer https://github.com/Weileill/desktoporganizer
scoop install desktop-organizer
```

### Option 3: direct download

Download `DesktopOrganizer.exe` from [Releases](https://github.com/Weileill/desktoporganizer/releases/latest), put it in any folder and run it.

> **"Windows protected your PC"**: SmartScreen shows this for new programs that don't have download history or a paid code-signing certificate yet. It does not mean anything harmful was found. Click **More info → Run anyway**, or use option 1 or 2 above, which don't trigger it. To check that your copy is genuine, compare it with `SHA256SUMS.txt` from the release, or run `gh attestation verify DesktopOrganizer.exe --repo Weileill/desktoporganizer` to confirm it was built by this repository's GitHub Actions. Background and the long-term fix (code signing): [docs/code-signing.md](docs/code-signing.md).

### Option 4: build it yourself

See [Building from source](#building-from-source).

## Usage

Run `DesktopOrganizer.exe` to open the settings window:

1. Pick a page on the left: **Layout**, **Categories**, **Appearance**, **Automation**, **Backups**, **About**.
2. The preview on the right updates as you change settings.
3. Click **Arrange now**. Not happy? Click **Undo**.

Settings are saved automatically.

| Page | What you can do |
| --- | --- |
| Layout | Sides for folders and files, sort key and order, grouping, new column per group, space between groups, monitor, margin |
| Categories | Add, delete and reorder categories; change name, colour and side; add or remove extensions (type several separated by commas or spaces). Extensions listed twice are highlighted |
| Appearance | Theme, accent colour, UI size, language; preview colours by file type or category, extension labels, folder and system icon colours |
| Automation | Re-arrange on changes, delay, start with Windows, start or stop the notification-area icon |
| Backups | Every saved layout, with restore and delete |

### Notification area

With automatic arranging or start-with-Windows on, a separate small process lives in the notification area. Right-click it to arrange, undo, toggle automatic arranging or start-with-Windows, or exit; double-click it to open the settings window. Closing the settings window ends that process completely, so it uses no memory while closed.

### Command line

```text
DesktopOrganizer                      Open the settings window
DesktopOrganizer --tray               Run in the notification area
DesktopOrganizer arrange              Arrange icons now
    --dry-run                         Show the plan without moving anything
    --no-backup                       Do not save the current layout first
    --settings <file>                 Use this settings file instead of the default
DesktopOrganizer undo                 Restore the most recent backup (repeat to go further back)
DesktopOrganizer restore [file]       Restore a backup file (default: the most recent)
DesktopOrganizer list                 List desktop icons and their positions
```

The exe is a GUI program, so in PowerShell pipe it to capture its output, e.g. `DesktopOrganizer list | Out-String`.

Example: arrange every morning with Task Scheduler. Action "Start a program", program `DesktopOrganizer.exe`, arguments `arrange`.

## Settings file

Location: `%APPDATA%\DesktopOrganizer\settings.json` (all defaults: [`docs/settings.example.json`](docs/settings.example.json)). Missing keys take their default values, and settings files from version 1.x keep working.

| Key | Default | Meaning |
| --- | --- | --- |
| `foldersSide` | `"Left"` | Side for folders and system icons: `"Left"` or `"Right"` |
| `filesSide` | `"Right"` | Side for files: `"Left"` or `"Right"` |
| `sortBy` | `"Name"` | `"Name"`, `"Extension"`, `"Size"`, `"Modified"`, `"Created"` |
| `descending` | `false` | Reverse the order |
| `groupFilesByCategory` | `true` | Group files by `categories` |
| `newColumnPerGroup` | `true` | Start each group in a new column |
| `groupGap` | `0` | Empty columns between groups (0–3) |
| `margin` | `4` | Distance from the screen edges in pixels |
| `monitor` | `0` | `0` is the main monitor, `1`, `2`… the others |
| `watchDesktop` | `false` | Re-arrange when the desktop changes |
| `watchDelaySeconds` | `5` | Seconds to wait after a change |
| `language` | `"auto"` | `"auto"`, `"en"`, `"zh-TW"` |
| `categories` | see example | Category list, **in placement order**. Each has `name` and `extensions`, optionally `color` (`"#RRGGBB"`) and `side` (`"Left"`/`"Right"`, overrides `filesSide`). Files matching none go to "Other" |
| `theme` | `"System"` | `"System"`, `"Light"`, `"Dark"` |
| `accentColor` | `"#2563EB"` | Accent colour |
| `uiScale` | `1.0` | UI size, 0.8–1.6 |
| `previewColorBy` | `"Extension"` | Preview colours: `"Extension"` or `"Category"` |
| `previewLabels` | `true` | Show extensions on preview icons |
| `folderColor`, `systemColor`, `otherColor` | | Colours of folders, system icons and "Other" files |
| `extensionColors` | `{}` | Per-extension colours, e.g. `{ ".pdf": "#E11D48" }` |

Custom categories (design files in their own group, on the left, placed first):

```json
{
  "categories": [
    { "name": "Design", "extensions": [".fig", ".psd", ".ai", ".sketch"], "color": "#D946EF", "side": "Left" },
    { "name": "Shortcuts", "extensions": [".lnk", ".url"] },
    { "name": "Documents", "extensions": [".pdf", ".docx", ".xlsx", ".pptx", ".txt"] }
  ]
}
```

If the settings file has a syntax error, the app does not overwrite it; the window offers to open it or to keep a copy and start over. Backups: `%APPDATA%\DesktopOrganizer\backups\`.

## Good to know

- **"Auto arrange icons" is turned off** while arranging, because Windows ignores custom positions when it is on. Undo restores that setting too.
- **"Align icons to grid"**: when on, Explorer nudges icons a few pixels onto its own grid. That is expected; half a cell is kept free at the right and bottom edges so nothing is pushed off-screen.
- **Too many icons**: if they don't fit on one screen, the gaps and the new-column-per-group rule are dropped first; if it still doesn't fit, the preview says so in red. Hold Ctrl and scroll on the desktop to make icons smaller.
- **Multiple monitors**: you can choose the monitor, but this has only been tested with a single monitor so far. Reports are welcome.
- Run it with **normal rights** (not "Run as administrator"), otherwise it cannot reach your desktop.

## How it works

The app uses the documented Windows Shell COM interfaces to get the desktop's folder view (`IShellWindows::FindWindowSW` → `IShellBrowser` → `IFolderView2`), reads every icon's name and position, and moves icons with `IFolderView::SelectAndPositionItems`. The layout logic (grouping, sorting, columns) is a pure function with unit tests.

The window uses [egui](https://github.com/emilk/egui), drawn by a built-in multi-threaded CPU rasteriser (no GPU driver is loaded), with the system's Segoe UI and Microsoft JhengHei fonts memory-mapped rather than copied. The notification-area mode is plain Win32 and loads no UI library.

```
src/
  main.rs        Chooses window, notification-area or command-line mode
  layout.rs      Layout engine (pure, tested)
  settings.rs    Settings file (compatible with 1.x)
  backup.rs      Backups
  shell.rs       Windows Shell COM interfaces and the desktop view
  organizer.rs   Connects the shell and the layout engine
  tray.rs        Notification area and desktop watcher (Win32)
  cli.rs         Command line
  gui/           Settings window: pages, preview, theme, widgets, CPU rasteriser
```

## Building from source

Requires Windows, [Rust](https://rustup.rs/) (stable) and Visual Studio Build Tools with "Desktop development with C++".

```powershell
git clone https://github.com/Weileill/desktoporganizer.git
cd desktoporganizer
cargo test
cargo build --release
```

The exe is `target\release\DesktopOrganizer.exe`.

Releasing: bump the version in `Cargo.toml`, update [`CHANGELOG.md`](CHANGELOG.md) and push a matching `v*` tag (for example `git tag v2.1.0 && git push origin v2.1.0`). GitHub Actions builds, tests, writes SHA-256 checksums and a build provenance attestation, publishes the release and updates the Scoop manifest. If signing credentials are configured, the exe is signed too (see [docs/code-signing.md](docs/code-signing.md)).

## Contributing

Issues and pull requests are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
