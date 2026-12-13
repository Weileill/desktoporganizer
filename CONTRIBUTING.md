# Contributing

Thanks for helping! Issues and pull requests are welcome in English or Chinese.

## Reporting a bug

Please include:

- Windows version and display scaling (e.g. Windows 11 24H2, 150%).
- Number of monitors and desktop icon size (small / medium / large).
- What you expected and what happened.
- The output of `DesktopOrganizer arrange --dry-run | Out-String` and `DesktopOrganizer list | Out-String` if
  relevant (remove any file names you do not want to share).

## Development

Requirements: Windows, [Rust](https://rustup.rs/) stable and Visual Studio Build Tools with
"Desktop development with C++" (for the MSVC linker and the resource compiler).

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo run --release            # settings window
cargo run --release -- list    # command line
```

Layout of the code:

- `src/layout.rs` – the pure layout engine. Put new arranging behaviour here and cover it with tests.
- `src/settings.rs`, `src/backup.rs` – file formats. Keep them backwards compatible: add keys, don't rename
  or remove them, and give new keys defaults.
- `src/shell.rs` – COM calls to the Explorer desktop. Keep it thin.
- `src/tray.rs` – the notification-area process (plain Win32; don't pull the GUI stack in here, it is what
  keeps that process at a few MB).
- `src/gui/` – the settings window: `pages.rs` (pages), `preview.rs` (preview and colours), `widgets.rs`,
  `theme.rs`, and the window/rasteriser plumbing in `window.rs` and `raster.rs`.

Testing on your own desktop: `DesktopOrganizer arrange` saves a backup first, and
`DesktopOrganizer undo` puts everything back (including the auto-arrange and align-to-grid settings).

## Pull requests

- Keep changes focused and describe what changed and why.
- Make sure `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass (CI runs them).
- User-facing text uses `t("English", "中文")` from `src/i18n.rs`; please provide both when you can.
- Add a line to `CHANGELOG.md` under an "Unreleased" heading.
