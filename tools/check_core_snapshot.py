"""Gate check: the checked copy of ricemath-core equals its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails, and its path is named.
"""

import hashlib
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_listing(folder: pathlib.Path) -> dict[str, str] | str:
    """Return path -> sha256 from SNAPSHOT, or a problem text."""
    try:
        text = (folder / "SNAPSHOT").read_text(encoding="utf-8")
    except OSError as error:
        return f"SNAPSHOT: {error}"
    listed: dict[str, str] = {}
    for line in text.splitlines():
        if line.startswith("file "):
            parts = line.split(" ", 2)
            if len(parts) != 3:
                return f"SNAPSHOT: bad line: {line}"
            listed[parts[2]] = parts[1]
    return listed


def check(folder: pathlib.Path) -> list[str]:
    """Return the problems found; each one names a file."""
    listed = read_listing(folder)
    if isinstance(listed, str):
        return [listed]
    problems = []
    present = set()
    for full in sorted(folder.rglob("*")):
        name = full.relative_to(folder).as_posix()
        if full.is_symlink():
            problems.append(f"{name}: linked file")
        elif full.is_file() and name != "SNAPSHOT":
            present.add(name)
    problems.extend(f"{name}: extra" for name in sorted(present - set(listed)))
    for name, digest in sorted(listed.items()):
        full = folder / name
        if full.is_symlink():
            continue
        if not full.is_file():
            problems.append(f"{name}: missing")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            problems.append(f"{name}: changed")
    return problems


def self_test() -> int:
    """Work on copies below target/; each fault must be found and named."""
    base = ROOT / "target" / "core-snapshot-test"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    if check(DEFAULT):
        sys.stderr.write("self-test: the real folder is not clean\n")
        return 1
    cases = {}
    for name in ("changed", "missing", "extra", "linked"):
        cases[name] = base / name
        shutil.copytree(DEFAULT, cases[name], symlinks=True)
    with (cases["changed"] / "src" / "measured.rs").open("ab") as handle:
        handle.write(b" ")
    (cases["missing"] / "src" / "dual.rs").unlink()
    (cases["extra"] / "src" / "extra.rs").write_text("\n", encoding="utf-8")
    (cases["linked"] / "NOTICE").unlink()
    (cases["linked"] / "NOTICE").symlink_to(DEFAULT / "NOTICE")
    expected = {
        "changed": "src/measured.rs: changed",
        "missing": "src/dual.rs: missing",
        "extra": "src/extra.rs: extra",
        "linked": "NOTICE: linked file",
    }
    for name, folder in cases.items():
        found = check(folder)
        if expected[name] not in found:
            sys.stderr.write(f"self-test: case {name} gave {found}\n")
            return 1
    shutil.rmtree(base, ignore_errors=True)
    sys.stdout.write("check_core_snapshot self-test: ok\n")
    return 0


def main() -> int:
    """Run the self-test or check one folder."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        sys.stderr.write(f"check_core_snapshot: {problem}\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
