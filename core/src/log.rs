//! A hash-chained, append-only message log.
//!
//! Each entry commits to the previous one with BLAKE3, so a modified or deleted
//! entry is detectable by the peer that received it. This is what makes the
//! "always-on desktop node holds your queue" idea safe: the mailbox cannot
//! quietly rewrite history, and the same chain lets two devices reconcile
//! their copies after being offline (DESIGN.md §7 Q4).
//!
//! It is a tamper-evidence mechanism, not a consensus protocol. Two peers that
//! both wrote while partitioned will need a merge rule; that is open question
//! §7 Q4 and is not decided here.

/// One sealed entry in the chain.
#[derive(Clone, Debug)]
pub struct Entry {
    pub sequence: u64,
    /// BLAKE3 over (`previous`, `sequence`, `payload`).
    pub hash: [u8; 32],
    /// The envelope, as stored. Not re-encoded on read.
    pub payload: Vec<u8>,
}

/// Computes the hash of the next entry.
pub fn next_hash(_previous: &[u8; 32], _sequence: u64, _payload: &[u8]) -> [u8; 32] {
    todo!("DESIGN.md §2.4")
}

/// Walks a chain and reports the first index that does not verify.
pub fn verify(_entries: &[Entry]) -> Result<(), u64> {
    todo!("DESIGN.md §2.4")
}
