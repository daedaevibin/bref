//! The GTK4 shell, shared by Linux and Windows.
//!
//! One crate, two build targets, on purpose: two copies of a GTK4 UI diverge
//! within a week, and the differences between the platforms are packaging, not
//! widgets (see `linux/` and `windows/`).
//!
//! Builds without GTK today so the workspace compiles on a machine that has no
//! GTK development headers. The first real screen replaces this file's body
//! with a relm4 `Component` (DESIGN.md §4.1) — and `gtk4` + `relm4` are added
//! to `Cargo.toml` at that point, never to `bref-core`.
//!
//! Deliberately absent: libadwaita. The two visual profiles in DESIGN.md §3
//! are enforced by our own token layer, which libadwaita would override.

fn main() {
    // Replace with: relm4::RelmApp::new("group.verz.bref").run::<App>(());
    println!(
        "bref-desktop {} — wire format {} — shell not implemented (DESIGN.md §4)",
        env!("CARGO_PKG_VERSION"),
        bref_core::WIRE_VERSION
    );
}
