//! The iroh endpoint: dial by `NodeId`, QUIC underneath, relays as a fallback.
//!
//! This module owns the network and nothing else. It hands bytes to
//! [`crate::protocol::Envelope`] and never inspects what it carries — the
//! transport is not allowed to know whether a payload is a message, a receipt,
//! or a prekey bundle.
//!
//! Post-quantum note (DESIGN.md §8.4): the QUIC handshake can use
//! `X25519MLKEM768` via `iroh`'s `tls-aws-lc-rs` feature, which protects the
//! hop. The ratchet keys come from Olm's own X25519 exchange and are *not*
//! post-quantum. Enabling the flag does not make the messages post-quantum, and
//! this comment exists so nobody later claims that it does.

/// Protocol identifier for the connection handshake. Bumped when the framing
/// changes incompatibly, so older peers fail to connect rather than misparse.
pub const ALPN: &[u8] = b"bref/1";

/// How long to wait for a direct path before accepting the relayed one.
pub const DIRECT_PATH_GRACE_MS: u64 = 800;

/// One live endpoint, owning the iroh node for the process lifetime.
pub struct Transport {
    // iroh::Endpoint
}

impl Transport {
    /// Binds a new endpoint using the `transport` key from
    /// [`crate::identity::PublicIdentity`].
    pub fn bind(_node_key: [u8; 32]) -> Result<Self, TransportError> {
        todo!("DESIGN.md §2.4")
    }

    /// Sends one envelope to a peer, opening a connection if needed.
    pub fn send(&self, _peer: [u8; 32], _envelope: &[u8]) -> Result<(), TransportError> {
        todo!("DESIGN.md §2.4")
    }
}

#[derive(Debug)]
pub enum TransportError {
    /// No relay reachable, and no direct path.
    Unreachable,
    /// The peer's `NodeId` did not match the key we pinned during pairing.
    IdentityMismatch,
}
