//! Establishing and advancing a session: Triple-DH in, Double Ratchet out.
//!
//! Interfaces: X3DH, then Olm. Neither is implemented here — vodozemac does
//! both, is audited by Least Authority, and is pinned at 0.12 in the workspace
//! manifest. This module is the thin layer that maps prekey bundles and
//! one-time keys onto Olm's account/session API, and nothing more.
//!
//! Rule: **do not reimplement a ratchet.** If a requirement cannot be met with
//! vodozemac's public API, it is a design change for DESIGN.md §7, not code.

use crate::identity::PublicIdentity;

/// What a peer needs before it can send a first message. Signal calls this a
/// prekey bundle; the shape is unchanged.
#[derive(Clone, Debug)]
pub struct PreKeyBundle {
    /// The peer's signing identity.
    pub identity: PublicIdentity,
    /// Signed by `identity.signing`, so a tampered bundle is rejected.
    pub signed_prekey: [u8; 32],
    pub signed_prekey_signature: [u8; 64],
    /// Consumed once. `None` means fall back to a reused signed prekey.
    pub one_time_key: Option<[u8; 32]>,
}

/// An established, ratcheting 1:1 session.
///
/// Wraps `vodozemac::olm::Session` once the dependency lands. It is not
/// `Clone`: a session that exists twice diverges.
pub struct Session {
    // vodozemac::olm::Session
}

impl Session {
    /// Runs the handshake from the initiating side.
    pub fn initiate(_bundle: &PreKeyBundle, _identity: &crate::identity::Identity) -> Self {
        todo!("DESIGN.md §2.4")
    }

    /// Encrypts one message and advances the sending chain.
    pub fn encrypt(&mut self, _plaintext: &[u8]) -> Vec<u8> {
        todo!("DESIGN.md §2.4")
    }

    /// Decrypts one message and advances the receiving chain.
    ///
    /// Returns an error rather than panicking on a bad tag: a peer sending
    /// garbage must not be able to crash the process.
    pub fn decrypt(&mut self, _ciphertext: &[u8]) -> Result<Vec<u8>, SessionError> {
        todo!("DESIGN.md §2.4")
    }
}

#[derive(Debug)]
pub enum SessionError {
    /// The tag did not verify, or the ciphertext was malformed.
    Undecryptable,
    /// Older than the ratchet's replay window.
    Stale,
}
