<p align="center">
  <img src="docs/icon.png" width="96" alt="Desktop Organizer icon">
</p>

<h1 align="center">Desktop Organizer</h1>

<p align="center">
  Tidy your Windows desktop in one click: folders on one side, files on the other, sorted by name, extension, size or date, and re-arranged automatically when something new lands on your desktop.
</p>

<p align="center">
  <a href="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml"><img src="https://github.com/Weileill/desktoporganizer/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Weileill/desktoporganizer/releases/latest"><img src="https://img.shields.io/github/v/release/Weileill/desktoporganizer" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Weileill/desktoporganizer" alt="MIT License"></a>
</p>

<p align="center"><a href="README.md">繁體中文</a> · <b>English</b></p>

---

## Features

- **Two sides**: folders (plus system icons such as This PC and Recycle Bin) on one side, files on the other, or both on the same side.
- **Grouped by type**: shortcuts, documents, images, videos, audio, archives, code, programs… each group starts its own column. Categories and extensions are configurable.
- **Sorting**: name (natural order like Explorer: `file2` before `file10`), extension, size, date modified or date created, ascending or descending.
- **Live preview** of the result before anything moves.
- **Undo**: the current layout is backed up before every arrange; undo repeatedly to step back (the last 20 layouts are kept).
- **Keep it tidy automatically**: runs in the notification area and re-arranges when items are added, removed or renamed (it waits while you are typing a new name).
- **Start with Windows**, **multi-monitor** choice, **English / Traditional Chinese** UI.
- **Command line** for scripts and Task Scheduler.
- **Moves icons only**: never moves, renames or deletes your files.
- One small executable. Windows 10/11 already include .NET Framework 4.8, so **there is no runtime to install**.

Example result:

<p align="center"><img src="docs/example-layout.png" width="720" alt="Example: system icons and folders on the left, files grouped by type on the right"></p>

## Install

**Requirements**: Windows 10 or 11.

### Option 1: download

1. Download `DesktopOrganizer.exe` from [Releases](https://github.com/Weileill/desktoporganizer/releases/latest).
2. Put it in any folder and double-click it.

### Option 2: install script (adds a Start menu shortcut)

```powershell
irm https://raw.githubusercontent.com/Weileill/desktoporganizer/main/install.ps1 | iex
```

Installs to `%LOCALAPPDATA%\Programs\DesktopOrganizer` without admin rights. To uninstall, download [`install.ps1`](install.ps1) and run `.\install.ps1 -Uninstall`.

### Option 3: build from source

See [Building from source](#building-from-source).

> **SmartScreen**: the executable is not code-signed, so Windows may show "Windows protected your PC" the first time. Click *More info* → *Run anyway*. You can verify the download against `SHA256SUMS.txt` in the release, or build it yourself.

## Usage

### Window

Run `DesktopOrganizer.exe`, choose where folders and files go, how to sort and whether to group by type. The preview updates as you change options. Click **Arrange now** to apply and **Undo** to go back.

| Option | Meaning |
| --- | --- |
| Folders on / Files on | Left or right. System icons go with folders. |
| Sort by | Name, extension, size, date modified, date created |
| Descending order | Reverse the sort |
| Group files by type | Split files into the configured categories |
| Start each group in a new column | Turn off to pack groups together |
| Monitor | Which screen to use when you have several |
| Re-arrange automatically… | Closing the window keeps the app running in the notification area |
| Start with Windows | Starts minimized to the notification area |

**Edit categories…** opens the settings file in Notepad; save it and switch back to the window to apply.

### Notification area

With automatic re-arranging on, closing the window keeps the app in the notification area. Right-click the icon to arrange, undo, toggle automatic mode or exit; double-click to open the window.

### Command line

```text
DesktopOrganizer                      Open the settings window
DesktopOrganizer --tray               Start minimized to the notification area
DesktopOrganizer arrange [options]    Arrange icons now
    --dry-run                         Show the plan without moving anything
    --no-backup                       Do not save the current layout first
    --settings <file>                 Use this settings file instead of the default
DesktopOrganizer undo                 Restore the most recent backup (repeat to go further back)
DesktopOrganizer restore [file]       Restore a backup file (default: the most recent)
DesktopOrganizer list                 List desktop icons and their positions
```

It is a windowed app, so in PowerShell pipe its output to read it, e.g. `DesktopOrganizer list | Out-String` (or use `Start-Process -Wait`).

For example, to tidy up every morning, create a Task Scheduler task that starts `DesktopOrganizer.exe` with the argument `arrange`.

## Settings

File: `%APPDATA%\DesktopOrganizer\settings.json` (full defaults in [`docs/settings.example.json`](docs/settings.example.json)). Missing keys use their defaults.

| Key | Default | Meaning |
| --- | --- | --- |
| `foldersSide` | `"Left"` | Folders and system icons: `"Left"` or `"Right"` |
| `filesSide` | `"Right"` | Files: `"Left"` or `"Right"` |
| `sortBy` | `"Name"` | `"Name"`, `"Extension"`, `"Size"`, `"Modified"`, `"Created"` |
| `descending` | `false` | Reverse the sort |
| `groupFilesByCategory` | `true` | Group files using `categories` |
| `newColumnPerGroup` | `true` | Each group starts a new column |
| `margin` | `4` | Distance from the screen edge, in pixels |
| `monitor` | `0` | `0` = primary monitor, `1`, `2`… = others |
| `watchDesktop` | `false` | Re-arrange when the desktop changes |
| `watchDelaySeconds` | `5` | Quiet period before re-arranging |
| `language` | `"auto"` | `"auto"`, `"en"` or `"zh-TW"` |
| `categories` | see example | Ordered list of categories; **the order is the layout order**. Unmatched files go to "Other". |

Custom categories example:

```json
{
  "categories": [
    { "name": "Design", "extensions": [".fig", ".psd", ".ai", ".sketch"] },
    { "name": "Shortcuts", "extensions": [".lnk", ".url"] },
    { "name": "Documents", "extensions": [".pdf", ".docx", ".xlsx", ".pptx", ".txt"] }
  ]
}
```

Backups are stored in `%APPDATA%\DesktopOrganizer\backups\`.

## Good to know

- **"Auto arrange icons" is turned off** when arranging, because Windows ignores custom positions while it is on. Undo restores that setting too.
- **"Align icons to grid"**: when it is on, Explorer nudges icons a few pixels onto its own grid. That is expected; half a cell is kept free at the right and bottom so icons are never pushed off the screen.
- **Too many icons**: if they do not fit on one screen, groups are packed together first; if it still does not fit you get a warning. Smaller desktop icons (right-click the desktop → View) help.
- **Multiple monitors**: you can choose the target monitor, but so far it has only been tested on single-monitor setups. Reports are welcome.
- Run it **without** "Run as administrator"; an elevated process cannot reach your desktop.

## How it works

The app talks to the documented Windows Shell COM interfaces (`IShellWindows.FindWindowSW` → `IShellBrowser` → `IFolderView2`) to read each desktop icon and its position, then moves icons with `IFolderView::SelectAndPositionItems`. The layout logic (grouping, sorting, columns) is a pure, shell-independent function covered by unit tests.

```
src/DesktopOrganizer/
  Core/          Layout engine, settings, backups (pure, testable)
  Shell/         Windows Shell COM interop and desktop view wrapper
  UI/            WinForms window, preview, tray, folder watcher
  Organizer.cs   Connects the shell to the layout engine
  Cli.cs         Command-line mode
tests/           xUnit tests
```

## Building from source

Requires Windows and the [.NET SDK](https://dotnet.microsoft.com/download) (8 or later).

```powershell
git clone https://github.com/Weileill/desktoporganizer.git
cd desktoporganizer
dotnet build -c Release
dotnet test
```

Output: `src\DesktopOrganizer\bin\Release\net48\DesktopOrganizer.exe`.

To publish a release, update [`CHANGELOG.md`](CHANGELOG.md) and push a `v*` tag (e.g. `git tag v1.1.0 && git push origin v1.1.0`); GitHub Actions builds, tests and creates the release.

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
