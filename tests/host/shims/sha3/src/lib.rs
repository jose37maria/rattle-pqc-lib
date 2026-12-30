//! The part of rattle-sha3's interface that this library uses, over RustCrypto's sha3.
use rustcrypto::digest::{Digest, ExtendableOutput, Update, XofReader};

pub fn sha3_256(data: &[u8], output: &mut [u8; 32]) {
    output.copy_from_slice(&rustcrypto::Sha3_256::digest(data));
}

pub fn shake128(data: &[u8], output: &mut [u8]) {
    let mut h = rustcrypto::Shake128::default();
    h.update(data);
    h.finalize_xof().read(output);
}

pub fn shake256(data: &[u8], output: &mut [u8]) {
    let mut h = rustcrypto::Shake256::default();
    h.update(data);
    h.finalize_xof().read(output);
}

/// Only what `combine` calls: absorb, then take all 32 bytes at once.
pub struct KeccakState(rustcrypto::Sha3_256);

impl KeccakState {
    pub fn sha3_256() -> KeccakState {
        KeccakState(rustcrypto::Sha3_256::new())
    }
    pub fn append(&mut self, data: &[u8]) {
        Update::update(&mut self.0, data);
    }
    pub fn extract(&mut self, output: &mut [u8], wipe: bool) {
        assert!(wipe && output.len() == 32);
        output.copy_from_slice(&Digest::finalize_reset(&mut self.0));
    }
}
