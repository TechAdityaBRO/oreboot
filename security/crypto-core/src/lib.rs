#![no_std]

//! Small, allocation-free cryptographic verification primitives for Oreboot.
//!
//! This crate deliberately contains no home-grown cryptographic algorithms.
//! It wraps maintained RustCrypto implementations and accepts trust material
//! from its caller; it does not embed a signing key or decide which key is trusted.

use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

/// SHA-256 digest size in bytes.
pub const SHA256_SIZE: usize = 32;
/// Ed25519 public-key size in bytes.
pub const ED25519_PUBLIC_KEY_SIZE: usize = 32;
/// Ed25519 signature size in bytes.
pub const ED25519_SIGNATURE_SIZE: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerifyError {
    InvalidPublicKey,
    InvalidSignature,
}

/// Computes SHA-256 using the maintained RustCrypto implementation.
pub fn sha256(message: &[u8]) -> [u8; SHA256_SIZE] {
    let digest = Sha256::digest(message);
    let mut output = [0u8; SHA256_SIZE];
    output.copy_from_slice(&digest);
    output
}

/// Strictly verifies an Ed25519 signature over the exact supplied message.
///
/// The caller must authenticate the public key through a separate trust-root
/// policy. A mathematically valid signature from an untrusted key is not
/// evidence that an image or update is trusted.
pub fn verify_ed25519(
    public_key: &[u8; ED25519_PUBLIC_KEY_SIZE],
    signature: &[u8; ED25519_SIGNATURE_SIZE],
    message: &[u8],
) -> Result<(), VerifyError> {
    let key = VerifyingKey::from_bytes(public_key)
        .map_err(|_| VerifyError::InvalidPublicKey)?;
    let signature = Signature::from_bytes(signature);
    key.verify_strict(message, &signature)
        .map_err(|_| VerifyError::InvalidSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_hex<const N: usize>(hex: &str) -> [u8; N] {
        assert_eq!(hex.len(), N * 2);
        let mut bytes = [0u8; N];
        for (index, pair) in hex.as_bytes().chunks_exact(2).enumerate() {
            let digit = |value: u8| match value {
                b'0'..=b'9' => value - b'0',
                b'a'..=b'f' => value - b'a' + 10,
                _ => panic!("invalid lowercase hexadecimal test vector"),
            };
            bytes[index] = (digit(pair[0]) << 4) | digit(pair[1]);
        }
        bytes
    }

    #[test]
    fn sha256_matches_known_answer() {
        assert_eq!(
            sha256(b"abc"),
            decode_hex::<32>(
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            )
        );
    }

    #[test]
    fn ed25519_verifies_rfc8032_known_answer() {
        let public_key = decode_hex::<32>(
            "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
        );
        let signature = decode_hex::<64>(
            concat!(
                "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
                "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
            )
        );
        assert_eq!(verify_ed25519(&public_key, &signature, b""), Ok(()));
    }

    #[test]
    fn ed25519_rejects_modified_message() {
        let public_key = decode_hex::<32>(
            "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
        );
        let signature = decode_hex::<64>(
            concat!(
                "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
                "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
            )
        );
        assert_eq!(
            verify_ed25519(&public_key, &signature, b"not the signed message"),
            Err(VerifyError::InvalidSignature)
        );
    }

    #[test]
    fn ed25519_rejects_invalid_public_key() {
        // y = 2 is a canonical encoding that does not decompress to an
        // Edwards25519 point. All-0xff is accepted under ZIP-215 decoding.
        let mut public_key = [0u8; ED25519_PUBLIC_KEY_SIZE];
        public_key[0] = 2;
        let signature = [0u8; ED25519_SIGNATURE_SIZE];
        assert_eq!(
            verify_ed25519(&public_key, &signature, b""),
            Err(VerifyError::InvalidPublicKey)
        );
    }
}
