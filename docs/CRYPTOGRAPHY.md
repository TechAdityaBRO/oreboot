# Oreboot cryptography and trust model

## Current implementation

The `oreboot-crypto-core` crate is an allocation-free, `no_std` wrapper around maintained RustCrypto implementations:

- SHA-256 for content digests.
- Strict Ed25519 signature verification for signed metadata.

Known-answer tests cover SHA-256 and the RFC 8032 Ed25519 test vector. Negative tests cover a modified message and an invalid public key.

## Trust boundary

Signature verification and trust are different operations. The caller must obtain the public key from an authenticated trust store and apply an explicit key-rotation/revocation policy. A valid signature under an arbitrary attacker-supplied key must never authorize a boot image, driver, package, or update.

This crate does not yet:
- embed or provision a production signing key;
- verify the current UEFI executable or kernel at boot;
- provide secure key storage, entropy, or key generation;
- encrypt disks or files;
- claim Secure Boot integration or measured boot.

Those features require separate, reviewable designs and platform support. Never store private signing keys in the repository.

## Planned security sequence

1. Define a versioned, canonical signed boot manifest and authenticated trust-root provisioning.
2. Load a separate kernel image and verify its digest and Ed25519 signature before transferring control.
3. Add rollback-resistant version policy and key revocation/rotation.
4. Integrate platform Secure Boot and TPM measurement where supported.
5. Add storage encryption using a maintained AEAD implementation (AES-256-GCM or ChaCha20-Poly1305), with keys protected by a proper key-management design.
6. Add entropy collection and hardware-backed key protection where the platform supports it.

Do not invent cryptographic algorithms or use unauthenticated encryption. Do not claim a security property until it is active and tested on supported hardware.
