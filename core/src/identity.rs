//! Long-term identity, and the key separation that goes with it.
//!
//! Signal has one identity key pair. Bréf needs **two** public identities
//! derived from one seed, and conflating them is a security bug: the transport
//! identity is published to relays and DNS, the signing identity must not be.
//!
//! ```text
//! root      = 32 random bytes, generated here, sealed by the platform keystore
//! signing   = HKDF-SHA256(root, info = "bref/identity/v1", len = 32)
//! transport = HKDF-SHA256(root, info = "bref/iroh/v1",     len = 32)
//! ```
//!
//! Signal's XEdDSA trick (one Curve25519 key used for both agreement and
//! signing) is deliberately *not* copied. Two derived keys are simpler to
//! reason about, and iroh already wants a plain Ed25519 key for its `NodeId`.

/// Public identity of one device, as handed to a peer during pairing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublicIdentity {
    /// Signs envelopes and prekey bundles. Never given to the transport.
    pub signing: [u8; 32],
    /// The iroh `NodeId`. Public by design: relays and DNS records carry it.
    pub transport: [u8; 32],
}

/// A device identity. The seed never leaves this module.
pub struct Identity {
    root_seed: [u8; 32],
}

impl Identity {
    /// Generates a new identity from operating-system randomness.
    pub fn generate() -> Self {
        todo!("DESIGN.md §2.4")
    }

    /// Restores an identity from a seed read out of the platform keystore.
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self { root_seed: seed }
    }

    /// Derives the two public halves. Called once at startup, cached by the
    /// caller, never persisted by a platform.
    pub fn public(&self) -> PublicIdentity {
        todo!("DESIGN.md §2.4")
    }

    /// Wipes the seed. Called on lock, and on drop.
    pub fn zeroize(&mut self) {
        self.root_seed = [0u8; 32];
    }
}
