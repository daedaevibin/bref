# Linux

Packaging for the shared GTK4 shell in `../desktop`. The application code is
not here — `bref-desktop` builds identically on Linux and Windows, and only the
distribution differs.

## What belongs in this directory

| File | Purpose |
| --- | --- |
| `bref.desktop` | Desktop entry. `StartupWMClass=bref` must match the GTK app id or taskbars show two icons. |
| `icons/` | `hicolor/scalable/apps/bref.svg`, plus a 128px PNG fallback. |
| `group.verz.bref.metainfo.xml` | AppStream metadata; required by Flathub and by GNOME Software to show a name instead of a binary path. |
| `PKGBUILD` | Arch package. |
| `flatpak/` | Manifest and finish-args. Note: Flatpak's sandbox blocks the direct UDP path — test hole punching inside it before claiming relay-free operation. |
| `AppImage/` | Optional; bundles GTK and WebKit-free dependencies without root. |

## Build

```
cargo build --release -p bref-desktop
```

## Two things that are easy to get wrong here

- **Swap.** A swapped-out page holds decrypted message text. The launcher
  should not promise more than the platform gives; document encrypted swap as a
  requirement rather than assuming it (DESIGN.md §8.4).
- **Core dumps.** A crash writes the heap to `/var/lib/systemd/coredump`. Ship
  a drop-in with `LimitCore=0`, or the E2EE guarantee ends at the first segfault.
