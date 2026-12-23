# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [2.0.1] - 2026-12-23

### Fixed

- With "Align icons to grid" on, the bottom row (and sometimes the right column) of the screen was left
  empty. Icons are now placed on Explorer's own grid and snapped immediately, so every row and column is used.

### Changed

- Removed explanatory text from the settings window.

## [2.0.0] - 2026-12-14

Rewritten in Rust. Settings files, backups, the command line and the start-with-Windows entry from 1.x keep
working.

### Changed

- Much lighter: the notification-area process is now a separate plain Win32 program using about 2 MB of
  private memory (1.x kept the whole WinForms app resident, about 30 MB). The settings window uses about
  11 MB and exits completely when closed.
- New settings window with a sidebar (Layout, Categories, Appearance, Automation, Backups, About), cards,
  segmented controls and switches, rendered on the CPU so it also works over Remote Desktop.
- Settings are saved automatically.

### Added

- Live preview colours icons by file type: each extension gets its own shade of its category's colour, or
  switch to one colour per category. Hover for name, category and size; click a legend chip to change a colour.
- Category editor in the window: name, colour, side, extensions, order, add, delete and reset.
- Per-category side override and an optional gap between groups.
- Light, dark or system theme, accent colour and UI size.
- Backups page with restore and delete for every saved layout.
- Embedded version information, build provenance attestations, checksum verification in `install.ps1`,
  a Scoop bucket, and an optional code-signing step in the release workflow
  (see [docs/code-signing.md](docs/code-signing.md)).

### Fixed

- A malformed settings file is never overwritten; the window offers to open it or start over.

## [1.0.0] - 2026-12-14

### Added

- Arrange desktop icons with folders and files on separate (or the same) sides of the screen.
- Group files by configurable categories, each starting a new column.
- Sort by name (natural order), extension, size, date modified or date created, ascending or descending.
- Live preview of the planned layout.
- Automatic backup before each arrange, with multi-step undo and restore from any backup.
- Optional automatic re-arranging when desktop items are added, removed or renamed, from the notification area.
- Start with Windows, monitor selection, English and Traditional Chinese UI.
- Command-line mode: `arrange`, `undo`, `restore`, `list`.
- Install script and GitHub Actions CI / release workflows.

[2.0.1]: https://github.com/Weileill/desktoporganizer/releases/tag/v2.0.1
[2.0.0]: https://github.com/Weileill/desktoporganizer/releases/tag/v2.0.0
[1.0.0]: https://github.com/Weileill/desktoporganizer/releases/tag/v1.0.0
