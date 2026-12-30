# Building

> [!NOTE]
> These steps follow Rattle's and the components' own instructions. The build of this set as
> one Bazel module has not been run yet. If a step fails, each component still builds alone
> in its folder by its own instructions, which its authors have run.

## What you need

- An x86-64 Linux machine with AVX2. Rattle supports nothing else.
- For the compiler: Rattle's README asks for 12 cores, 32 GiB of memory and four to six
  hours. Mike Kelly reports 2 h 12 min with eight CPUs.
- [rustup](https://rustup.rs), GCC, Bash 4.4 or later, GNU coreutils 8.31 or later.
- [Bazelisk](https://github.com/bazelbuild/bazelisk) as `bazel`. `.bazelversion` names the
  Bazel version.
- Python 3 and git, for the checks in `tools/`.

## 1. Get the sources

```sh
git clone --recurse-submodules https://github.com/jose37maria/rattle-pqc-lib
git clone https://github.com/anthropics/rattle
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
```

The two clones must sit side by side, since `MODULE.bazel` looks for `../rattle/rattle`.

## 2. Build the Rattle compiler

```sh
cd rattle/rattle
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
```

The run can be silent for an hour. The result is `build/rattle`. rattle-mlkem's
[instructions](https://github.com/mikekelly/rattle-mlkem/blob/fbf0383b2637807169bbbc6c19354f45c2ae088e/docs/REPRODUCING.md)
give the SHA-256 that its authors got for this file, to compare with yours.

## 3. Check the set

```sh
cd ../../rattle-pqc-lib
python3 tools/check_pins.py
python3 tools/check_hygiene.py --strict
```

Neither needs the compiler. The first confirms that every component is at its locked commit
and that the commits the components pin for each other agree. The second repeats the search
behind [HYGIENE.md](HYGIENE.md).

## 4. Build the core

```sh
bazel build //:core
```

A Rattle build fails when a proof fails, so exit status 0 means that every proof of the core
checked. To build one primitive, name it: `bazel build //:mlkem`.

To run a component's own tests, work in its folder and follow its instructions. Each
component looks for Rattle at `../rattle/rattle` from its own folder, so link it there once:

```sh
ln -s ../../rattle components/rattle      # git ignores this link
cd components/rattle-mlkem
bazel build //fips203 //fips203/kats //mlkem //cli:mlkemcli
python3 -I tests/vectors.py bazel-bin/cli/mlkemcli
```

A component built in its own folder fetches its dependencies at the commits it pins, from
GitHub. Those are the same commits as the submodules here, which `check_pins.py` confirms.

## 5. The GPL module

```sh
ln -s ../../rattle gpl/rattle             # git ignores this link
cd gpl/pqc-rattle
bazel test //...
```

It is its own Bazel module and builds alone. See [gpl/README.md](../gpl/README.md).

## Depending on this library

Rattle has no package registry, and Bazel reads overrides only from the root module. So a
project that uses this library names every module itself. With this repository cloned next to
yours:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rattle_pqc_lib")
local_path_override(module_name = "rattle_pqc_lib", path = "../rattle-pqc-lib")

# One for each component that you use, and each one below it.
local_path_override(module_name = "rattle_mlkem", path = "../rattle-pqc-lib/components/rattle-mlkem")
local_path_override(module_name = "rattle_sha3", path = "../rattle-pqc-lib/components/rattle-sha3")
```

Copy the rest from this repository's [MODULE.bazel](../MODULE.bazel), with
`../rattle-pqc-lib/` before each path, and copy its Rust toolchain block as well.

Then depend on `@rattle_pqc_lib//:mlkem` and the other names in
[BUILD.bazel](../BUILD.bazel). If an alias gives trouble, name the component's library
directly, such as `@rattle_mlkem//mlkem`.

## Updating a component

1. Check out the new commit in the submodule.
2. Put the same commit in `components.lock.json`.
3. Run `python3 tools/check_pins.py`. It fails if another component still pins the old
   commit. In that case the other component's proofs were written against the old one, so
   update both together or neither.
4. Run `python3 tools/check_hygiene.py --write`, and read any count that changed.
5. Build, and update [CLAIMS.md](CLAIMS.md) from the component's own claims.
