# Contributing

Thanks for helping! Issues and pull requests are welcome in English or Chinese.

## Reporting a bug

Please include:

- Windows version and display scaling (e.g. Windows 11 24H2, 150%).
- Number of monitors and desktop icon size (small / medium / large).
- What you expected and what happened.
- The output of `DesktopOrganizer arrange --dry-run` and `DesktopOrganizer list` if relevant
  (remove any file names you do not want to share).

## Development

Requirements: Windows and the .NET SDK 8 or later. The app targets .NET Framework 4.8 so the
release is a single small exe with nothing extra to install.

```powershell
dotnet build
dotnet test
```

Layout:

- `src/DesktopOrganizer/Core` – pure logic (layout engine, settings, backups). Put new arranging
  behaviour here and cover it with tests in `tests/DesktopOrganizer.Tests`.
- `src/DesktopOrganizer/Shell` – COM interop with the Explorer desktop. Keep it thin.
- `src/DesktopOrganizer/UI` – WinForms window, preview, tray and watcher.

Testing on your own desktop: `DesktopOrganizer arrange` saves a backup first, and
`DesktopOrganizer undo` puts everything back.

## Pull requests

- Keep changes focused and describe what changed and why.
- Make sure `dotnet test` passes.
- User-facing text lives in `UI` and uses `L.T("English", "中文")`; please provide both when you can.
- Add a line to `CHANGELOG.md` under an "Unreleased" heading.
