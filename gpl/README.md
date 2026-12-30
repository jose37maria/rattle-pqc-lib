# The GPL module

`pqc-rattle` in this folder is [jiayaoqijia/pqc-rattle](https://github.com/jiayaoqijia/pqc-rattle),
a git submodule at the commit that [components.lock.json](../components.lock.json) names. It
is under the **GNU General Public License, version 3**. Its `LICENSE` and `THIRD_PARTY.md`
give the terms.

## Why it is apart

The core of this library is under MIT and Apache-2.0 licences. The GPL asks that a program
which includes GPL code be distributed under the GPL as a whole. To let you choose:

- Nothing in the core depends on this folder. `MODULE.bazel` and `BUILD.bazel` do not name it.
- No file from pqc-rattle is copied into this repository, and our FrodoKEM was not derived from
  its. The submodule is a pointer to its
  authors' repository.

If you build a program with pqc-rattle's crates and distribute it, the GPL applies to that
program. If you use only the core, it does not. This note is not legal advice.

`diff-test/` is ours. It links pqc-rattle to compare the core's FrodoKEM with it, so it is under
GPL-3.0 too.

## What it adds

ML-KEM-512, SLH-DSA, Falcon, HQC, FrodoKEM, NTRU, NTRU Prime, LMS, HSS, XMSS and several
newer schemes, with the hybrids that TLS and SSH use.

## What its proofs cover

Memory safety for its test programs, and no more. Its authors say that the results are
tested, not proved, and that nothing shows the code always ends or runs in constant time.
[Its own account](https://github.com/jiayaoqijia/pqc-rattle/blob/24c18ea47060706c14713d33b88cae89700004ec/SOUNDNESS.md)
is short and clear. For ML-KEM-768, ML-KEM-1024 and ML-DSA, prefer the core, where the code
is proved against a specification.

## Building it

It is its own Bazel module, and it expects Rattle at `../rattle/rattle` from its own folder.
With Rattle cloned next to this repository, as [BUILDING.md](../docs/BUILDING.md) says, link
it into this folder once and build:

```sh
ln -s ../../rattle gpl/rattle             # from the top of this repository; git ignores it
cd gpl/pqc-rattle && bazel test //...
```
