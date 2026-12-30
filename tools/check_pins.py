#!/usr/bin/env python3
# Copyright 2026 José Maria Antunes
# SPDX-License-Identifier: Apache-2.0
"""Check that the library is the set of upstream commits that components.lock.json names.

It checks, for every component:
  1. the commit recorded in this repository's index (the gitlink) is the locked commit;
  2. if the submodule is checked out, its HEAD is the locked commit and its tree is clean;
  3. its licence file starts as the locked licence says;
  4. every commit that its own MODULE.bazel pins for another component is the commit
     locked here, so that each proof is built against the dependency it was written for;
  5. the root MODULE.bazel overrides its Bazel module to its path.

Exit status 0 means every check passed. It needs only Python 3 and git.
"""

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LICENCE_START = {
    "MIT": "MIT License",
    "Apache-2.0": "Apache License",
    "GPL-3.0": "GNU GENERAL PUBLIC LICENSE",
}
OVERRIDE = re.compile(r"(git_override|local_path_override)\((.*?)\)", re.S)


def git(*args, cwd=ROOT):
    return subprocess.run(
        ["git", *args], cwd=cwd, capture_output=True, text=True, check=False
    ).stdout.strip()


def field(block, name):
    found = re.search(name + r'\s*=\s*"([^"]+)"', block)
    return found.group(1) if found else None


def overrides(module_file):
    """Return {module_name: (kind, commit or path)} for a MODULE.bazel file."""
    result = {}
    text = re.sub(r"(?m)^\s*#.*$", "", module_file.read_text(encoding="utf-8"))
    for kind, block in OVERRIDE.findall(text):
        name = field(block, "module_name")
        value = field(block, "commit") if kind == "git_override" else field(block, "path")
        if name:
            result[name] = (kind, value)
    return result


def main():
    lock = json.loads((ROOT / "components.lock.json").read_text(encoding="utf-8"))
    components = lock["components"]
    by_module = {c["bazel_module"]: c for c in components if c["bazel_module"]}
    root_overrides = overrides(ROOT / "MODULE.bazel")
    failures = []
    checks = 0

    def check(ok, message):
        nonlocal checks
        checks += 1
        if not ok:
            failures.append(message)

    for comp in components:
        name, path, commit = comp["name"], comp["path"], comp["commit"]
        directory = ROOT / path

        # 1. The gitlink in this repository's index.
        entry = git("ls-files", "-s", "--", path).split()
        check(
            len(entry) >= 2 and entry[0] == "160000" and entry[1] == commit,
            f"{name}: index records {entry[1] if len(entry) > 1 else 'nothing'}, lock says {commit}",
        )

        if not (directory / ".git").exists():
            print(f"  note  {name}: submodule not checked out, skipping checks 2 to 4")
            continue

        # 2. The checkout.
        head = git("rev-parse", "HEAD", cwd=directory)
        check(head == commit, f"{name}: checked out at {head}, lock says {commit}")
        dirty = git("status", "--porcelain", cwd=directory)
        check(not dirty, f"{name}: the checkout has local changes")

        # 3. The licence.
        licence = directory / "LICENSE"
        start = LICENCE_START[comp["license"]]
        text = licence.read_text(encoding="utf-8", errors="replace") if licence.exists() else ""
        check(start in text[:400], f"{name}: LICENSE does not start as {comp['license']}")

        # 4. The commits it pins for the other components.
        module_file = directory / "MODULE.bazel"
        if module_file.exists():
            for module, (kind, value) in overrides(module_file).items():
                if kind != "git_override" or module not in by_module:
                    continue
                want = by_module[module]["commit"]
                check(
                    value == want,
                    f"{name}: pins {module} at {value}, this library locks it at {want}",
                )

        # 5. The root override.
        module = comp["bazel_module"]
        if module:
            check(
                root_overrides.get(module) == ("local_path_override", path),
                f"{name}: root MODULE.bazel does not override {module} to {path}",
            )

    rattle = root_overrides.get("rattle")
    check(
        rattle == ("local_path_override", "../rattle/rattle"),
        "root MODULE.bazel does not override rattle to ../rattle/rattle",
    )

    for message in failures:
        print(f"  FAIL  {message}")
    print(f"check_pins: {checks - len(failures)} of {checks} checks passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
