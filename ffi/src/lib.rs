//! The only boundary between Kotlin and the core.
//!
//! # The rule
//!
//! Every function here takes or returns bytes, strings, and plain data. **No
//! function returns key material.** If a Kotlin caller could hold a signing
//! key, the invariant in `bref-core` has been broken at the boundary, which is
//! the one place it is easy to break.
//!
//! That is also why identity creation lives here rather than in Kotlin: the
//! core generates the seed, hands it to the platform keystore for sealing, and
//! never gives it back. Android stores a wrapped blob, not a key.
//!
//! # Surface (target, DESIGN.md §2)
//!
//! ```text
//! interface BrevCore {
//!     void open(storageDir: string, sealedSeed: bytes?);   // null = first run
//!     bytes sealedSeed();                                  // for the keystore
//!     string qrPayload();                                  // to draw, not to trust
//!     void pairWithQr(string scanned, bytes transcript);    // SPAKE2, §7 Q3
//!     bytes encrypt(peer: string, plaintext: bytes);        // envelope bytes
//!     bytes decrypt(envelope: bytes);                       // plaintext
//!     void send(peer: string, plaintext: bytes);            // encrypt + transport
//! }
//! ```
//!
//! Deferred until the core exists: message paging, attachment transfer, and
//! anything to do with groups.

/// Placeholder so the crate has a real symbol while the interface is designed.
///
/// Reads the version out of the core rather than repeating it, so a bumped
/// wire format cannot ship with a stale Android binding.
pub fn abi_version() -> u32 {
    u32::from(bref_core::WIRE_VERSION)
}
