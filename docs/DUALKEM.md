# DualKEM-1344 and FrodoKEM-1344

These two crates are this library's own code, under the Apache License 2.0.

> [!WARNING]
> New and unreviewed. DualKEM is not a standard, no cryptographer has examined it, and
> Rattle's compiler has not built either crate yet. Do not use them to protect anything.

## What they are

**`crates/frodokem1344`** is FrodoKEM-1344-SHAKE, the salted scheme, written for this library
from its specification. The only other FrodoKEM in Rattle that we know of is pqc-rattle's,
under the GPL.

**`crates/dualkem`** combines ML-KEM-1024 (rattle-mlkem) with that FrodoKEM:

```
public key  = ek1 ‖ ek2                                     23088 bytes
secret key  = dk1 ‖ dk2 ‖ SHA3-256(public key)              46288 bytes
ciphertext  = c1 ‖ c2                                       23264 bytes
secret      = SHA3-256("DualKEM-1344-v1" ‖ K1 ‖ K2 ‖ c1 ‖ c2 ‖ SHA3-256(public key))
```

The aim is a shared secret that stays safe while either scheme does. Both rest on learning
with errors, but only ML-KEM's version has the algebraic structure of a module, so an attack
on that structure would leave FrodoKEM standing. An attack on plain learning with errors
would break both. For protection against that, combine with a scheme from another family.

The usual hybrids of today pair ML-KEM with an elliptic curve, which a quantum computer
breaks. This one pairs two post-quantum schemes, at the price of about 23 KB each way.

The idea of hashing both secrets with both ciphertexts is not ours: it is a KEM combiner in
the style of Giacon, Heuer and Poettering (*KEM Combiners*, PKC 2018).

## What was taken from whom

| Idea | From |
|---|---|
| The proved ML-KEM-1024 and SHA-3 beneath, and a contract that names a specification | Mike Kelly's libraries |
| Source that builds with both Rattle and stable Rust, so that it can be tested anywhere | pqc-rattle |
| Choosing with masks instead of branches | rattle-crypto, and most KEM code |
| Known answers first, and a plain account of what is not proved | mlkem-rattle, and all of them |

No code was copied from any of them.

## Evidence

| Claim | Evidence |
|---|---|
| FrodoKEM gives its authors' known answer | **Tested**: 1 vector, for keys, ciphertext and secret |
| FrodoKEM agrees with an independent implementation | **Tested**: 200 random cases against pqc-rattle, each also with a damaged ciphertext |
| DualKEM's secret is the formula above; damage to either half changes it; bad keys are refused | **Tested**, over RustCrypto's ML-KEM and SHA-3 |
| The hash input determines K1, K2, c1, c2 and the key's hash | **Proved** in AnTT: `transcript-injective` |
| Two different sets of inputs with one secret give a collision of SHA3-256 | **Proved** in AnTT: `collision` |
| Absorbing the parts in turn absorbs their concatenation | **Proved** in AnTT: `streamed` |
| Decoding removes an error of less than 2^11; the masks and the sampler's comparison do what they should | **Proved** in AnTT, about the arithmetic: `theory/src/Frodo.antt` |
| The code meets those formulas | **Not proved.** `combine` states a contract, which Rattle has not checked |
| Memory safety | **Not proved yet.** It needs a Rattle build. The source has no `unsafe` |
| DualKEM is secure if one part is | **Not proved here.** It rests on the literature on combiners |
| Constant time; wiping of secrets | **Not shown**, and secrets are not wiped |

The proofs in `theory/` are about the mathematics. They are not about the Rust or Rattle
source: a person has to compare the two.

## Checking the proofs

They need AnTT, which builds in minutes, and not Rattle's compiler, which takes hours. With
Rattle cloned next to this repository at the commit in `components.lock.json`:

```sh
(cd ../rattle/antt && cargo build --release -p antt)
git submodule update --init components/rattle-sha3
ln -s ../../rattle components/rattle            # git ignores this link
cd theory && ../../rattle/antt/target/release/antt check --no-cache src
```

Exit status 0 means that AnTT accepted every proof. Fat link-time optimization needs a lot
of memory; on a small machine set `CARGO_PROFILE_RELEASE_LTO=off`.

## What comes next

1. Build both crates with Rattle, which proves memory safety or finds where it fails.
2. Prove `combine`'s contract, with `streamed`.
3. Prove FrodoKEM against a specification.
