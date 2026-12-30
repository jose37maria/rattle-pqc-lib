# rattle-pqc-lib

Post-quantum cryptography for [Rattle](https://github.com/anthropics/rattle), Anthropic's
research-preview language for machine-checked programs, as one library: a pinned and
attributed set of the community's implementations, behind one name for each primitive.

> [!WARNING]
> **Research code. Do not use it to protect anything.** Nothing here has had a security
> audit, nothing is proved to run in constant time, and Rattle itself is an unmaintained
> research preview with known holes.

> [!IMPORTANT]
> **Most of the cryptography here is other people's.** Everything under `components/` and
> `gpl/pqc-rattle` belongs to the authors named under [Credits](#credits). This library's own
> code is `crates/`: a FrodoKEM-1344 and DualKEM, which combines it with ML-KEM-1024. Rattle's
> compiler has not built any of this set yet: see [Status](#status).

## Why

Within two weeks of Rattle's release, several people had published ML-KEM in it. They differ
a great deal in what they prove, from memory safety alone to agreement with a specification
of FIPS 203, and each sits in its own repository with its own build. This library answers
three questions in one place:

1. **Which one do I use?** For each primitive it picks the implementation with the strongest
   published proof.
2. **What exactly is proved?** [docs/CLAIMS.md](docs/CLAIMS.md) puts every component's claims
   in one table, in the same words.
3. **Is this the code those claims are about?** Every component is pinned to a commit, and
   `tools/check_pins.py` checks that the set is consistent.

## New here: DualKEM-1344

Today's hybrids pair ML-KEM with an elliptic curve. **DualKEM-1344 pairs two post-quantum
schemes**, ML-KEM-1024 and FrodoKEM-1344, so that the shared secret is meant to stay safe
while either does. It comes with a FrodoKEM written for this library under a permissive
licence, and with theorems that AnTT has checked: the combiner's hash input determines every
part that goes into it, so two different exchanges can share a secret only through a
collision of SHA3-256.

It is new, unreviewed and no standard. [docs/DUALKEM.md](docs/DUALKEM.md) says what is proved,
what is tested and what is neither.

## What is in it

### Core, under permissive licences

| Name | Primitive | Standard | From | Proved against a specification |
|---|---|---|---|---|
| `//:mlkem` | ML-KEM-768, ML-KEM-1024 | FIPS 203 | rattle-mlkem | Yes: key generation, encapsulation, decapsulation |
| `//:mldsa` | ML-DSA-65, ML-DSA-87 | FIPS 204 | rattle-mldsa | Key generation and verification; signing up to 814 attempts |
| `//:x25519mlkem768` | Hybrid key exchange | RFC 10024 | rattle-x25519mlkem768 | Layouts and each side's result; agreement is tested |
| `//:secp384r1mlkem1024` | Hybrid key exchange | RFC 10024 | rattle-secp384r1mlkem1024 | Layouts and the ECDH half; full agreement is conditional |
| `//:sha3`, `//:keccak` | SHA-3, SHAKE | FIPS 202 | rattle-sha3 | Yes |
| `//:sha2` | SHA-256/384/512, HMAC | FIPS 180-4 | rattle-sha2 | Yes |
| `//:x25519` | X25519 | RFC 7748 | rattle-x25519 | Yes |
| `//:p384` | P-384 ECDH, ECDSA | SP 800-186 | rattle-p384 | Yes |
| `//:ct` | Branch-free select, compare, wipe | | rattle-crypto | Logical results only |
| `//:aead`, `//:chacha20`, `//:poly1305` | ChaCha20-Poly1305 | RFC 8439 | rattle-crypto | Partly: see the claims |
| `//:hkdf`, `//:hmac`, `//:blake3`, `//:ed25519` | Key derivation, MAC, hash, signature | | rattle-crypto | Partly: see the claims |

"Proved against a specification" means that the component's authors state a machine-checked
proof that the code computes what a specification written in AnTT says. That specification is
read against the standard by people, not proved against it.
[docs/CLAIMS.md](docs/CLAIMS.md) has the detail and the limits of each row.

### This library's own

| Name | Primitive | Evidence |
|---|---|---|
| `//:dualkem` | ML-KEM-1024 and FrodoKEM-1344 combined | Tested with stable Rust; theorems about the combiner |
| `//:frodokem1344` | FrodoKEM-1344-SHAKE | Known answer, and 200 random cases against pqc-rattle |

### Extra algorithms, under the GPL

[`gpl/pqc-rattle`](gpl/README.md) adds ML-KEM-512, SLH-DSA, Falcon, HQC, FrodoKEM, NTRU,
LMS, XMSS and others. Its proofs cover memory safety only, and its results are tested, not
proved. It is under the GNU General Public License, version 3, and it is kept apart from the
core: nothing in the core depends on it. A program that links it must follow the GPL.

## Using it

You need an x86-64 Linux machine with AVX2. Rattle publishes no binaries, and building its
compiler takes hours: [docs/BUILDING.md](docs/BUILDING.md) has the steps.

```sh
git clone --recurse-submodules https://github.com/jose37maria/rattle-pqc-lib
git clone https://github.com/anthropics/rattle        # next to it, then build the compiler
cd rattle-pqc-lib
python3 tools/check_pins.py                           # the set is the one that the lock names
bazel build //:core                                   # checks every proof of the core
```

In your own Rattle crate, depend on the names above:

```starlark
rattle_library(
    name = "my_protocol",
    deps = [
        "@rattle//library/std",
        "@rattle_pqc_lib//:mlkem",
        "@rattle_pqc_lib//:sha3",
    ],
)
```

Bazel reads path overrides only from the root module, so your `MODULE.bazel` must repeat
them. [docs/BUILDING.md](docs/BUILDING.md#depending-on-this-library) has the block to copy.

## Status

As of 30 December 2026:

| Check | Result |
|---|---|
| Every component is at its locked commit, and the commits that components pin for each other agree | **Passes** (`tools/check_pins.py`) |
| Every name in `BUILD.bazel` points at a public library that exists at the locked commit | **Checked by script** |
| Text search for axioms, `unsafe`, foreign calls and unproved targets | **None found** ([docs/HYGIENE.md](docs/HYGIENE.md)) |
| Bazel build of `//:core` with the Rattle compiler, which is what checks the proofs | **Not run yet** |
| Tests of `crates/` with stable Rust | **Pass** ([tests/host](tests/host/README.md)) |
| Theorems in `theory/`, checked by AnTT | **Accepted** ([docs/DUALKEM.md](docs/DUALKEM.md#checking-the-proofs)) |
| Tests and known answers of each component | **Not run here**: each component reports its own |

Until the build has been run, treat `MODULE.bazel` and `BUILD.bazel` as a proposal. The
proofs themselves are the components' own, at the commits their authors published.

## What was taken from each project

| Project | Licence | Taken |
|---|---|---|
| [mikekelly/rattle-crypto](https://github.com/mikekelly/rattle-crypto) and its libraries | MIT | ML-KEM, ML-DSA, the hybrids, SHA-3, SHA-2, X25519, P-384: the strongest proofs, and the habit of saying exactly which claim is proved and which is tested |
| [safdafang/rattle-crypto](https://github.com/safdafang/rattle-crypto) | Apache-2.0 | The constant-time helpers and the symmetric primitives. The idea of searching the sources for axioms, `unsafe` and unproved targets came from its CI; `tools/check_hygiene.py` is written from scratch |
| [jiayaoqijia/pqc-rattle](https://github.com/jiayaoqijia/pqc-rattle) | GPL-3.0 | Breadth: every algorithm the core lacks, kept apart in `gpl/` |
| [kriskwiatkowski/mlkem-rattle](https://github.com/kriskwiatkowski/mlkem-rattle) | none stated | No code. It is a careful account of how far proofs of a direct port get, and worth reading |
| [PraxisGrove/rattle-mlkem](https://github.com/PraxisGrove/rattle-mlkem) | none stated | No code |

## Layout

| Path | Contents |
|---|---|
| `crates/` | This library's own code: DualKEM and FrodoKEM-1344 |
| `theory/` | Theorems about them, for AnTT |
| `tests/host/` | Their tests, with stable Rust |
| `components/` | The permissive components, as git submodules at locked commits |
| `gpl/` | The GPL component, as a git submodule, a note on its licence, and a comparison test |
| `components.lock.json` | Each component's source, commit and licence |
| `MODULE.bazel`, `BUILD.bazel` | The Bazel module and one alias for each primitive |
| `tools/check_pins.py` | Checks the set against the lock |
| `tools/check_hygiene.py` | Counts the constructs that weaken a proof |
| `docs/` | [DualKEM](docs/DUALKEM.md), [the claims](docs/CLAIMS.md), [building](docs/BUILDING.md), [proof hygiene](docs/HYGIENE.md) |

## Credits

DualKEM, the FrodoKEM in `crates/` and the theorems in `theory/` are a project of José Maria
Antunes. All other cryptographic code and proofs are the work of:

- **Mike Kelly**: rattle-mlkem, rattle-mldsa, rattle-sha3, rattle-sha2, rattle-x25519,
  rattle-p384, rattle-x25519mlkem768 and rattle-secp384r1mlkem1024, which in turn port
  Microsoft SymCrypt, Cryspen's libcrux and HACL*, and others named in each `NOTICE`.
- **safdafang**: rattle-crypto.
- **jiayaoqijia**: pqc-rattle, and the sources its `THIRD_PARTY.md` names.
- **Anthropic**: Rattle and AnTT.

[NOTICE](NOTICE) has the licences.

## Licence

The files of this repository itself are under the [Apache License 2.0](LICENSE). Each
submodule keeps its own licence: MIT or Apache-2.0 under `components/`, GPL-3.0 under `gpl/`.

This project is independent. Anthropic and the authors above do not endorse it.
