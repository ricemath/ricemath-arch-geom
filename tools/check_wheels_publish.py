"""Gate check of .github/workflows/wheels.yml: the PyPI publish job and the Linux builds.

The file is read as plain text. Standard library only. Exits 1 with one line per problem.
PyPI refuses the linux_* tag that a Linux build with manylinux off makes. Run with --self-test
to check the Linux rules on known good and bad workflows, or give the path of a workflow file.
"""

import pathlib
import re
import sys
from collections.abc import Sequence

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
PIN = re.compile(r"@[0-9a-f]{40}\b")
NEEDS = re.compile(r"^    needs:\s*(.+)$", re.MULTILINE)
PYPI_ENV = re.compile(r"^      name: pypi\s*$", re.MULTILINE)
MANYLINUX_OFF = re.compile(r"""\bmanylinux:\s*(["']?)off\1(?![\w-])""")
UBUNTU = re.compile(r"\bubuntu-[\w.-]+")
LIST_ITEM = re.compile(r"^( *)- ")
CAPI_BUILD = re.compile(r"cargo build\b.*-p ricemath-arch-geom-capi\b")
NOT_LINUX = re.compile(r"^\s*(?:-\s+)?if:\s*runner\.os\s*!=\s*'Linux'\s*$", re.MULTILINE)


def jobs_of(lines: Sequence[str]) -> dict[str, list[str]]:
    """Map each job name under the top-level jobs key to its lines."""
    jobs: dict[str, list[str]] = {}
    current = None
    in_jobs = False
    for line in lines:
        if line == "jobs:":
            in_jobs = True
            continue
        if in_jobs and re.match(r"^  [A-Za-z_][\w-]*:\s*$", line):
            current = line.strip()[:-1]
            jobs[current] = []
            continue
        if current is not None:
            jobs[current].append(line)
    return jobs


def trigger_problems(text: str) -> list[str]:
    """Return the problems of the tag trigger."""
    problems = []
    if re.search(r'tags:\s*\[?\s*"?v\*"?', text):
        problems.append("a v* tag trigger starts the wheels workflow")
    if '"py-v*"' not in text:
        problems.append("the py-v* tag trigger is missing")
    return problems


def publish_problems(jobs: dict[str, list[str]]) -> list[str]:
    """Return the problems of the publish job."""
    if "publish" not in jobs:
        return ["job publish is missing"]
    body = "\n".join(jobs["publish"])
    problems = []
    needs = NEEDS.search(body)
    build_jobs = [name for name in jobs if name != "publish"]
    if not needs or not any(name in needs.group(1) for name in build_jobs):
        problems.append("job publish does not need the build jobs")
    if not PYPI_ENV.search(body) or "url: https://pypi.org/p/pyrmatharchgeom" not in body:
        problems.append("job publish environment is not pypi with the pyrmatharchgeom url")
    if "refs/tags/py-v" not in body:
        problems.append("job publish does not run only on py-v* tags")
    if "pattern: wheels-*" not in body:
        problems.append("job publish does not take only the wheels-* artifacts")
    if "pypa/gh-action-pypi-publish@" not in body or "packages-dir: dist" not in body:
        problems.append("job publish does not publish dist with pypa/gh-action-pypi-publish")
    if "python/pyproject.toml" not in body:
        problems.append("job publish has no version check against python/pyproject.toml")
    if "id-token: write" not in body:
        problems.append("job publish has no id-token: write")
    return problems


def permission_problems(jobs: dict[str, list[str]]) -> list[str]:
    """Return the jobs other than publish that request id-token."""
    return [
        f"job {name} has id-token"
        for name, job in jobs.items()
        if name != "publish" and any("id-token" in line for line in job)
    ]


def pin_problems(lines: list[str]) -> list[str]:
    """Return the uses lines that are not pinned to a full commit."""
    return [
        f"line {number} uses an action not pinned to 40 hex characters"
        for number, line in enumerate(lines, 1)
        if re.match(r"^\s*(?:-\s*)?uses:", line) and not PIN.search(line)
    ]


def list_items(lines: list[str]) -> list[str]:
    """Return each list item (a step or a matrix entry) with its deeper indented lines."""
    items = []
    for start, line in enumerate(lines):
        match = LIST_ITEM.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        end = start + 1
        while end < len(lines) and (
            not lines[end].strip() or len(lines[end]) - len(lines[end].lstrip()) > indent
        ):
            end += 1
        items.append("\n".join(lines[start:end]))
    return items


def linux_item_problems(name: str, item: str, runners: list[str]) -> list[str]:
    """Return the problems of one step or matrix entry of a job with these ubuntu runners."""
    problems = []
    is_maturin = "PyO3/maturin-action@" in item
    if MANYLINUX_OFF.search(item):
        off = runners if is_maturin else UBUNTU.findall(item)
        problems += [f"job {name}: manylinux is off for runner {runner}" for runner in off]
    if is_maturin and runners:
        script = item.partition("before-script-linux:")[2]
        if not CAPI_BUILD.search(script):
            problems.append(f"job {name}: before-script-linux does not build the C library")
    elif CAPI_BUILD.search(item) and runners and not NOT_LINUX.search(item):
        problems.append(f"job {name}: the host build of the C library also runs on Linux")
    return problems


def extra_only(job: Sequence[str]) -> bool:
    """Tell whether the job uploads artifacts and all of them have names that start with extra-."""
    lines = [line for line in job if not line.lstrip().startswith("#")]
    uploads = [item for item in list_items(lines) if "actions/upload-artifact@" in item]
    names = [re.search(r"^\s+name:\s*(\S+)", item, re.MULTILINE) for item in uploads]
    return bool(names) and all(m is not None and m.group(1).startswith("extra-") for m in names)


def linux_problems(jobs: dict[str, list[str]]) -> list[str]:
    """Return the problems of the Linux builds (a job with only extra- artifacts is not checked)."""
    problems = []
    for name, job in jobs.items():
        if extra_only(job):
            continue
        lines = [line for line in job if not line.lstrip().startswith("#")]
        runners = sorted(set(UBUNTU.findall("\n".join(lines))))
        for item in list_items(lines):
            problems += linux_item_problems(name, item, runners)
    return problems


GOOD = """jobs:
  wheels:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - { os: ubuntu-24.04-arm, arch: aarch64 }
          - { os: macos-15, arch: arm64, manylinux: "off" }
    steps:
      - name: C library
        if: runner.os != 'Linux'
        run: cargo build --release -p ricemath-arch-geom-capi
      - uses: PyO3/maturin-action@0000000000000000000000000000000000000000
        with:
          manylinux: auto
          before-script-linux: |
            cargo build --release -p ricemath-arch-geom-capi
"""


UPLOAD = """      - uses: actions/upload-artifact@0000000000000000000000000000000000000000
        with:
          name: {}
          path: x
"""


def self_test() -> list[str]:
    """Return the failures of the Linux rules on known workflows (empty when they work)."""
    entry = "{ os: ubuntu-24.04-arm, arch: aarch64 }"
    off = "manylinux is off for runner ubuntu-24.04-arm"
    bad = [
        (GOOD.replace("manylinux: auto", f"manylinux: {value}"), off)
        for value in ('"off"', "'off'", "off")
    ]
    bad += [
        (GOOD.replace(entry, '{ os: ubuntu-24.04-arm, manylinux: "off" }'), off),
        (GOOD.replace(entry, 'os: ubuntu-24.04-arm\n            manylinux: "off"'), off),
        (GOOD.replace("before-script-linux", "before-script"), "does not build the C library"),
        (GOOD.replace("        if: runner.os != 'Linux'\n", ""), "also runs on Linux"),
    ]
    host = GOOD.replace("        if: runner.os != 'Linux'\n", "")
    extra = host.replace("steps:\n", "steps:\n" + UPLOAD.format("extra-sdist"), 1)
    plain = host.replace("steps:\n", "steps:\n" + UPLOAD.format("wheels-x"), 1)
    first = UPLOAD.format("extra-sdist")
    mixed = extra.replace(first, first + UPLOAD.format("wheels-x"))
    bad += [(plain, "also runs on Linux"), (mixed, "also runs on Linux")]
    failures = [
        f"bad workflow {number} not rejected with {wanted!r}"
        for number, (text, wanted) in enumerate(bad, 1)
        if not any(wanted in problem for problem in linux_problems(jobs_of(text.splitlines())))
    ]
    extra_jobs = jobs_of(extra.splitlines())
    failures += [f"extra- workflow rejected: {x}" for x in linux_problems(extra_jobs)]
    failures += [f"good workflow rejected: {x}" for x in linux_problems(jobs_of(GOOD.splitlines()))]
    return failures


def check(text: str) -> list[str]:
    """Return the list of problems found in the workflow text."""
    lines = text.splitlines()
    jobs = jobs_of(lines)
    return (
        trigger_problems(text)
        + publish_problems(jobs)
        + permission_problems(jobs)
        + pin_problems(lines)
        + linux_problems(jobs)
    )


def main() -> None:
    """Check the repository workflow or the given file, or run the self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_wheels_publish self-test: {failure}", file=sys.stderr)
        if failures:
            sys.exit(1)
        print("check_wheels_publish self-test: bad Linux builds rejected, good one accepted")
        return
    path = pathlib.Path(sys.argv[1]) if sys.argv[1:] else WORKFLOW
    problems = check(path.read_text(encoding="utf-8"))
    for problem in problems:
        print(f"gate: ERROR: wheels.yml: {problem}", file=sys.stderr)
    if problems:
        sys.exit(1)
    print("wheels.yml: publish job, py-v* trigger, pins and Linux builds are as required")


if __name__ == "__main__":
    main()
