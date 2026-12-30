# Tests with stable Rust

These test `crates/frodokem1344` and `crates/dualkem` without Rattle's compiler.

```sh
git submodule update --init gpl/pqc-rattle     # for its copy of the known answers
cd tests/host && cargo test
```

- `frodokem1344` is plain Rust and is compiled as it stands.
- `dualkem` is Rattle. `build.rs` removes its contracts and attributes, which only Rattle
  reads, and compiles the rest unchanged.
- SHA-3 and ML-KEM come from RustCrypto here, under the names and signatures of rattle-sha3
  and rattle-mlkem (`shims/`), since those build only with Rattle. So these tests say nothing
  about how the crates behave with the proved components.

`gpl/diff-test` compares our FrodoKEM with pqc-rattle's in 200 random cases, each with a
damaged ciphertext. It links GPL code, so it lives there and is under GPL-3.0.
