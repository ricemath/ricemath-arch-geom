#!/usr/bin/env python3
"""Check the checked copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and its path is named.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "vendor", "generated", "num-core")


def check(folder):
    """Return a list of problems (each names a file)."""
    problems = []
    listed = {}
    try:
        with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as handle:
            for line in handle.read().splitlines():
                if line.startswith("file "):
                    parts = line.split(" ", 2)
                    if len(parts) != 3:
                        problems.append(f"bad line: {line}")
                        continue
                    listed[parts[2]] = parts[1]
    except OSError as error:
        return [f"SNAPSHOT: {error}"]
    present = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                problems.append(f"{os.path.relpath(full, folder)}: linked file")
        for name in files:
            present.add(os.path.relpath(os.path.join(root, name), folder))
    present.discard("SNAPSHOT")
    for path, digest in sorted(listed.items()):
        full = os.path.join(folder, path)
        if os.path.islink(full):
            continue
        if not os.path.isfile(full):
            problems.append(f"{path}: missing")
            continue
        with open(full, "rb") as handle:
            if hashlib.sha256(handle.read()).hexdigest() != digest:
                problems.append(f"{path}: changed")
    for path in sorted(present - set(listed)):
        if not os.path.islink(os.path.join(folder, path)):
            problems.append(f"{path}: extra")
    return problems


def self_test():
    """Work on copies below target/ and check that each fault is found and named."""
    base = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "core-snapshot-test")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    cases = {}

    def fresh(name):
        folder = os.path.join(base, name)
        shutil.copytree(DEFAULT, folder, symlinks=True)
        return folder

    if check(DEFAULT):
        print("self-test: the real folder is not clean", file=sys.stderr)
        return 1
    folder = fresh("changed")
    with open(os.path.join(folder, "src", "measured.rs"), "ab") as handle:
        handle.write(b" ")
    cases["changed"] = (folder, "src/measured.rs: changed")
    folder = fresh("missing")
    os.remove(os.path.join(folder, "src", "dual.rs"))
    cases["missing"] = (folder, "src/dual.rs: missing")
    folder = fresh("extra")
    with open(os.path.join(folder, "src", "extra.rs"), "w", encoding="utf-8") as handle:
        handle.write("\n")
    cases["extra"] = (folder, "src/extra.rs: extra")
    folder = fresh("linked")
    os.remove(os.path.join(folder, "NOTICE"))
    os.symlink(os.path.join(DEFAULT, "NOTICE"), os.path.join(folder, "NOTICE"))
    cases["linked"] = (folder, "NOTICE: linked file")
    for name, (folder, expected) in cases.items():
        found = check(folder)
        if expected not in found:
            print(f"self-test: case {name} gave {found}", file=sys.stderr)
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
