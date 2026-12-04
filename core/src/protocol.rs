//! The wire envelope, and the metadata that is deliberately absent from it.
//!
//! Signal's envelope names the sender. Bréf's does not: a relay sees packets
//! between two `NodeId`s, and has no reason to learn which human is behind
//! either, or which conversation a packet belongs to. What the relay can infer
//! is written down in DESIGN.md §8 — this module is where that promise is kept.

/// One encrypted message as it goes over the transport.
///
/// Absent by design: sender identity, recipient identity, timestamp, message
/// type, conversation id. A relay that logs every byte learns packet sizes and
/// timing, which §8 already concedes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    /// Always [`crate::WIRE_VERSION`] for messages we send.
    pub version: u8,
    /// Ratchet message number, used for ordering and replay rejection.
    pub counter: u32,
    /// Opaque to everyone but the session.
    pub ciphertext: Vec<u8>,
}

impl Envelope {
    /// Serialises with `postcard`. The encoding is versioned, so an old peer
    /// fails cleanly on an unknown version instead of misparsing fields.
    pub fn to_bytes(&self) -> Vec<u8> {
        todo!("DESIGN.md §2.4")
    }

    pub fn from_bytes(_bytes: &[u8]) -> Result<Self, EnvelopeError> {
        todo!("DESIGN.md §2.4")
    }
}

#[derive(Debug)]
pub enum EnvelopeError {
    /// A version this build does not speak.
    UnsupportedVersion(u8),
    /// Truncated or unparseable.
    Malformed,
}
