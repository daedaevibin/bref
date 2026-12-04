//! Bréf core — the entire end-to-end encryption, in one crate, with no UI and
//! no OS assumptions.
//!
//! Linking:
//! - **Linux and Windows**: `bref-desktop` links this crate directly.
//! - **Android**: `bref-ffi` wraps it for Kotlin through UniFFI.
//!
//! # Invariant
//!
//! Nothing outside this crate ever sees key material. The FFI takes bytes and
//! returns bytes; no function returns a secret, a ratchet key, or a root seed.
//! A platform that wants to "handle keys natively" is a bug report, not a
//! feature request (DESIGN.md §8).
//!
//! # Module map, with Signal as the base design
//!
//! Signal is the reference architecture. Bréf keeps its primitives and replaces
//! its transport. The mapping is written down so that a diff against Signal is
//! always possible — when we deviate, it should be a decision, not a drift.
//!
//! | Module | Signal equivalent | What changes |
//! | --- | --- | --- |
//! | [`identity`] | identity key pair, XEdDSA | split into signing key + NodeId |
//! | [`session`] | X3DH, then Double Ratchet | Olm via vodozemac, no server |
//! | [`protocol`] | Signal message envelope | no sender identity on the wire |
//! | [`storage`] | SQLCipher database | rusqlite, key from the platform keystore |
//! | [`log`] | message store | hash-chained and mergeable |
//! | [`transport`] | Signal service (central) | iroh, no server we operate |

pub mod identity;
pub mod log;
pub mod protocol;
pub mod session;
pub mod storage;
pub mod transport;

/// Wire format version. Bumped when [`protocol::Envelope`] changes in a way an
/// older peer cannot parse.
pub const WIRE_VERSION: u8 = 1;
