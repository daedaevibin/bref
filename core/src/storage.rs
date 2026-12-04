//! Persistence. One SQLite file per device, opened by the core, never by a UI.
//!
//! Signal uses SQLCipher. Bréf has a simpler problem to solve: the platform
//! already knows how to keep a secret, so the core asks it for one key and
//! uses that key to seal the database. Per platform that means Keystore on
//! Android, DPAPI on Windows, and a passphrase- or TPM-derived key on Linux
//! (DESIGN.md §8.4).
//!
//! Nothing in this module is allowed to return plaintext to a caller outside
//! the core.

use crate::protocol::Envelope;

/// The on-device store: session state, the message log, and the peer list.
pub struct Store {
    // rusqlite::Connection, opened with the platform-provided key
}

impl Store {
    /// Opens (or creates) the database at `path` using a 32-byte key that the
    /// platform supplied. The key is not retained after this call.
    pub fn open(_path: &str, _key: &[u8; 32]) -> Result<Self, StoreError> {
        todo!("DESIGN.md §2.4")
    }

    /// Appends one envelope, returning its sequence number.
    pub fn append(&mut self, _envelope: &Envelope) -> Result<u64, StoreError> {
        todo!("DESIGN.md §2.4")
    }

    /// Reads everything after `sequence`, oldest first.
    pub fn since(&self, _sequence: u64) -> Result<Vec<Envelope>, StoreError> {
        todo!("DESIGN.md §2.4")
    }
}

#[derive(Debug)]
pub enum StoreError {
    /// The key did not open the database.
    WrongKey,
    Io(String),
}
