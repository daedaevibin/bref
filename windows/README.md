# Windows

Packaging for the shared GTK4 shell in `../desktop`. No separate UI code: the
widget tree is identical to Linux, and Xtrios09 owns the build and installer.

## What belongs in this directory

| File | Purpose |
| --- | --- |
| `build-msys2.sh` | `pacman -S mingw-w64-x86_64-gtk4 mingw-w64-x86_64-rust`, then `cargo build --release`. |
| `bundle-dlls.sh` | Copies `libgtk-4-1.dll`, `libgio-2.0-0.dll`, `libglib-2.0-0.dll`, `libgobject-2.0-0.dll`, `libgraphene-1.0-0.dll`, `libpango-1.0-0.dll` and the `share/glib-2.0/schemas` tree next to the exe. A GTK app that runs locally and fails on a clean machine is almost always a missing schema. |
| `bref.rc` | `VERSIONINFO` resource, so Explorer shows a name and version instead of `bref-desktop.exe`. |
| `bref.manifest` | Declares per-monitor DPI awareness and the supported OS list. Without it Windows bitmap-scales the window and the text turns to mush. |
| `installer/` | Inno Setup or WiX. Register `bref://` for pairing links; do not write to `HKLM` unless the installer actually needs admin. |

## Two things that are easy to get wrong here

- **DPAPI is per-user, not per-machine.** It protects the database key from
  someone who steals the disk, and does nothing against malware running in the
  same session. Do not describe it as stronger than that (DESIGN.md §8.4).
- **Pagefile.** Same problem as Linux swap: decrypted pages can reach
  `pagefile.sys`. There is no per-process opt-out, so this is a stated
  limitation, not a shipped mitigation.
- **Crash dumps.** Set `HKLM\SOFTWARE\Microsoft\Windows\Windows Error
  Reporting\LocalDumps\bref-desktop.exe` to Disabled in the installer, or WER
  captures the heap.
