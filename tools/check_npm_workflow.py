"""Gate check of the npm publish workflow, .github/workflows/npm.yml.

The file is read as plain text, line by line. Standard library only. The rules:

1. A step that runs `npm publish` without `--dry-run` must sit in a job or step whose
   `if:` requires a tag run of `npm-v`. Otherwise it can run on workflow_dispatch.
2. A job that runs a real `npm publish` must set `environment: npm`.
3. Every `tags:` list must be `npm-v*`.
4. The file must compare the tag with `npm-v` + the version of wasm/js/package.json.
5. Every `uses:` line must pin an action by a 40-character commit sha.

Each problem prints as `file:line: rule`. Exit 1 when a problem is found. Run with
--self-test to check known good and bad workflow text, or give the path of a workflow file.
"""

import pathlib
import re
import sys
from collections.abc import Sequence

PUBLISH = re.compile(r"\bnpm\s+publish\b")
DRY_RUN = "--dry-run"
TAG_IF = re.compile(r"github\.ref_type\s*==\s*'tag'")
TAG_PREFIX = re.compile(r"startsWith\(\s*github\.ref_name\s*,\s*'npm-v'\s*\)")
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
STEP = re.compile(r"^      - ")
IF_LINE = re.compile(r"^\s*(?:-\s+)?if:\s*(.*)$")
ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$")
TAGS = re.compile(r"^\s*tags:\s*(.*)$")
TAG_PATTERN = re.compile(r"""^\[\s*['"]?npm-v\*['"]?\s*\]$|^['"]?npm-v\*['"]?$""")
TAG_CHECK = re.compile(r"npm-v\$version")
PACKAGE_JSON = "wasm/js/package.json"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA = re.compile(r"@[0-9a-f]{40}$")


def tag_guarded(condition: str) -> bool:
    """Return True when an if: condition requires a tag run of npm-v."""
    return bool(TAG_IF.search(condition) and TAG_PREFIX.search(condition))


def step_start(lines: list[str], index: int) -> int:
    """Return the index of the step line that holds lines[index]."""
    start = index
    while start > 0 and not STEP.match(lines[start]) and not JOB.match(lines[start]):
        start -= 1
    return start


def step_condition(lines: list[str], start: int) -> str:
    """Return the if: text of the step that begins at lines[start]."""
    end = start + 1
    while end < len(lines) and not STEP.match(lines[end]) and not JOB.match(lines[end]):
        end += 1
    for line in lines[start:end]:
        match = IF_LINE.match(line)
        if match:
            return match.group(1)
    return ""


def job_of(lines: list[str], index: int) -> tuple[int, str]:
    """Return the line index and name of the job that holds lines[index]."""
    for number in range(index, -1, -1):
        match = JOB.match(lines[number])
        if match:
            return number, match.group(1)
    return -1, ""


def job_condition(lines: list[str], job_line: int) -> str:
    """Return the job-level if: text of the job that starts at lines[job_line]."""
    for line in lines[job_line + 1:]:
        if JOB.match(line):
            break
        if line.startswith("    if:"):
            return IF_LINE.match(line).group(1)
    return ""


def job_has_environment(lines: list[str], job_line: int) -> bool:
    """Return True when the job at lines[job_line] sets environment: npm."""
    for line in lines[job_line + 1:]:
        if JOB.match(line):
            break
        if ENVIRONMENT.match(line):
            return True
    return False


def publish_guarded(lines: list[str], index: int) -> bool:
    """Return True when a real npm publish at lines[index] needs a tag run of npm-v."""
    job_line, _job = job_of(lines, index)
    if tag_guarded(step_condition(lines, step_start(lines, index))):
        return True
    return job_line >= 0 and tag_guarded(job_condition(lines, job_line))


def line_problems(name: str, lines: list[str], index: int) -> list[str]:
    """Return the problems that one line of the workflow breaks, by file and line."""
    number = index + 1
    line = lines[index]
    found: list[str] = []
    tags = TAGS.match(line)
    if tags and not TAG_PATTERN.match(tags.group(1).strip()):
        found.append(f"{name}:{number}: tag pattern is not npm-v*")
    uses = USES.match(line)
    if uses and not SHA.search(uses.group(1)):
        found.append(f"{name}:{number}: action is not pinned by a 40-character sha")
    if PUBLISH.search(line) and DRY_RUN not in line and not publish_guarded(lines, index):
        found.append(f"{name}:{number}: npm publish without --dry-run can run "
                     "on workflow_dispatch")
    return found


def problems_in(name: str, text: str) -> list[str]:
    """Return one line per rule the workflow text breaks, naming the file and line."""
    lines = text.split("\n")
    found: list[str] = []
    has_tag_check = False
    publishing_jobs: dict[int, tuple[str, int]] = {}
    for index, line in enumerate(lines):
        found.extend(line_problems(name, lines, index))
        if "npm-v" in line and TAG_CHECK.search(line):
            has_tag_check = True
        job_line, job = job_of(lines, index)
        if PUBLISH.search(line) and DRY_RUN not in line and job_line >= 0:
            publishing_jobs.setdefault(job_line, (job, index + 1))
    for job_line, (job, number) in publishing_jobs.items():
        if not job_has_environment(lines, job_line):
            found.append(f"{name}:{number}: job {job} publishes without environment: npm")
    if not has_tag_check:
        found.append(f"{name}:1: tag/version check is missing: the tag must equal "
                     f"npm-v plus the version of {PACKAGE_JSON}")
    return found


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

BAD_DISPATCH = GOOD.replace(
    "        if: github.event_name == 'workflow_dispatch'\n"
    "        run: npm publish --dry-run --access public",
    "        run: npm publish --access public")
BAD_ENVIRONMENT = GOOD.replace("    environment: npm\n", "")
BAD_TAG = GOOD.replace("tags: ['npm-v*']", "tags: ['v*']")
BAD_TAG_CHECK = GOOD.replace("npm-v$version", "$version")
BAD_SHA = GOOD.replace(
    "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
    "actions/checkout@v4")


def self_test() -> int:
    """Check the good text passes and each bad text fails with its rule."""
    cases = [
        ("good", GOOD, None),
        ("dispatch publish", BAD_DISPATCH, "can run on workflow_dispatch"),
        ("no environment", BAD_ENVIRONMENT, "without environment: npm"),
        ("tag pattern", BAD_TAG, "tag pattern is not npm-v*"),
        ("tag check", BAD_TAG_CHECK, "tag/version check is missing"),
        ("unpinned action", BAD_SHA, "not pinned by a 40-character sha"),
    ]
    failures = 0
    for label, text, expected in cases:
        found = problems_in("self-test.yml", text)
        if expected is None:
            ok = not found
        else:
            ok = any(expected in item for item in found) and all(
                ":" in item and item.count(":") >= 2 for item in found)
        if not ok:
            failures += 1
            print(f"npm workflow self-test FAILED: {label}: {found}", file=sys.stderr)
    if failures:
        return 1
    print("npm workflow self-test: OK")
    return 0


def main(argv: Sequence[str]) -> int:
    """Run the self-test or check each named workflow file."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py --self-test | FILE", file=sys.stderr)
        return 2
    try:
        text = pathlib.Path(argv[0]).read_text(encoding="utf-8")
    except OSError as error:
        print(f"{argv[0]}: cannot read: {error}", file=sys.stderr)
        return 1
    found = problems_in(argv[0], text)
    for item in found:
        print(item, file=sys.stderr)
    if found:
        return 1
    print(f"{argv[0]}: npm workflow OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
