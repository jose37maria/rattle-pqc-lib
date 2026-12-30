# What is proved, and what is not

This page gathers what each component's authors say about their own proofs, at the commits
that [components.lock.json](../components.lock.json) names. We have not rechecked any of it:
the Bazel build that checks the proofs has not been run on this set yet. Each row links to
the component's own claims, which are the authority.

## Reading the table

- **Safe and total**: Rattle proves that the code has no undefined behaviour, never panics
  and always ends.
- **Matches a specification**: Rattle proves that the code computes what a specification in
  AnTT (which Mike Kelly's libraries call the twin) computes. People read the twin against
  the standard. No machine proves that step.
- **Tested**: compared with known answers or with another implementation.

This library's own crates are not in these tables: see [DUALKEM.md](DUALKEM.md).

## Core

| Component | Safe and total | Matches a specification | Tested against | Notable limits |
|---|---|---|---|---|
| [rattle-mlkem](https://github.com/mikekelly/rattle-mlkem/blob/fbf0383b2637807169bbbc6c19354f45c2ae088e/docs/CLAIMS.md) | Proved | Proved for ML-KEM-768 and ML-KEM-1024: key generation, encapsulation with the key check, decapsulation with implicit rejection | NIST ACVP, Wycheproof, C2SP CCTV, Go, OpenSSL | No ML-KEM-512. Sampling stops after 2^64 steps. Randomness and wiping are the caller's |
| [rattle-mldsa](https://github.com/mikekelly/rattle-mldsa/blob/5e0d88b5c39bbae434aeb791908c11a0920e0ad0/docs/CLAIMS.md) | Proved | Proved for key generation and verification. Signing matches the specification's first 814 attempts | NIST ACVP, Wycheproof, C2SP CCTV, OpenSSL 3.5 | No ML-DSA-44 |
| [rattle-sha3](https://github.com/mikekelly/rattle-sha3/tree/74185faa48d67e42f3b32d1404e2fdb7fa183626) | Proved | Proved: Keccak-f[1600], the six one-shot functions, the streaming sponge | NIST CAVP | Nothing tests that wiping clears memory |
| [rattle-sha2](https://github.com/mikekelly/rattle-sha2/tree/917a2f28aa20026a19ffb1c5fb2e102ed3e6b0c3) | Proved | Proved: SHA-384/512 and HMAC for every input, SHA-256 up to 2^61 − 1 bytes | Its claims list them | |
| [rattle-x25519](https://github.com/mikekelly/rattle-x25519/tree/49998022bca3ce25831544485374f5f0ecf722de) | Proved | Proved against two specifications: HACL*'s, and RFC 7748's procedure as written | RFC 7748 | Locked at the commit the hybrid pins, not the newest |
| [rattle-p384](https://github.com/mikekelly/rattle-p384/tree/32cf15836bdecb335224cd28ae69063468d3188a) | Proved | Proved, with the group laws. ECDH, ECDSA sign and verify | NIST CAVP and ACVP, Wycheproof, RFC 6979 | The order of the full curve group is open |
| [rattle-x25519mlkem768](https://github.com/mikekelly/rattle-x25519mlkem768/blob/c8c8d2d246a15495bbecc78ee3558d9aa4800c10/docs/CLAIMS.md) | Proved | Proved: the layout of shares and secret, each side's result, failure handling | Vectors built from NIST ACVP, Wycheproof and CCTV; OpenSSL 3.5 | That both sides get the same secret is tested, not proved |
| [rattle-secp384r1mlkem1024](https://github.com/mikekelly/rattle-secp384r1mlkem1024/tree/1fc2ead683eeee1d92b0c7f8ac7adf8d1e97f6e3) | Proved | Proved: layouts, and that honest sides agree on the ECDH bytes | Its claims list them | Agreement on the whole secret holds only if ML-KEM decapsulation succeeds |
| [rattle-crypto](https://github.com/safdafang/rattle-crypto/tree/c3fed3c169c9b2f185ebbb58f5051003135e67b4) | Proved | In part: field arithmetic for Curve25519, Poly1305 and ML-KEM's mod 3329; compression; the constant-time helpers' logical results; the AEAD round trip | RFC vectors, OpenSSL 3 | Whole algorithms are not proved against their standards. Its CI uses a prebuilt toolchain from a third party |

Where two components offer the same primitive, the library names the one with the stronger
proof. rattle-crypto also has ML-KEM-768, SHA-3, SHA-2 and X25519; the names in
[BUILD.bazel](../BUILD.bazel) point at Mike Kelly's instead. They remain reachable as
`@rattle_crypto//mlkem:crypto_mlkem` and so on.

The sizes in [HYGIENE.md](HYGIENE.md) give a rough sense of proof effort. rattle-mlkem has
about four lines of AnTT for each line of Rattle. rattle-crypto has about one for each three.

## GPL module

| Component | Safe | Total | Matches a specification | Tested against |
|---|---|---|---|---|
| [pqc-rattle](https://github.com/jiayaoqijia/pqc-rattle/blob/24c18ea47060706c14713d33b88cae89700004ec/SOUNDNESS.md) | Proved for its 22 test programs | Not shown | Not proved: nobody has written contracts yet | NIST ACVP, Wycheproof, RFCs, reference code |

Its authors say plainly that the proofs are about memory safety, and that they do not show
that the results are right.

## Not proved anywhere

- **Constant time.** Rattle cannot state it. Several components avoid branches on secrets in
  the source, but nothing shows that the compiled code keeps that property.
- **That secrets are wiped.** A compiler may remove a store that nothing reads.
- **Security of the schemes.** The proofs are about code meeting a specification. They say
  nothing about whether ML-KEM or ML-DSA resist attack.
- **The specifications against the standards.** People reviewed them.
- **The front of the Rattle compiler.** Rattle trusts the step from source to its
  intermediate form. Its
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists that and the other known holes.
