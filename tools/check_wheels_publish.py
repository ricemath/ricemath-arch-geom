"""Gate check of .github/workflows/wheels.yml: the PyPI publish job, read as plain text.

Standard library only. Exits 1 with one line per problem.
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
PIN = re.compile(r"@[0-9a-f]{40}\b")
NEEDS = re.compile(r"^    needs:\s*(.+)$", re.MULTILINE)
PYPI_ENV = re.compile(r"^      name: pypi\s*$", re.MULTILINE)


def jobs_of(lines: list[str]) -> dict[str, list[str]]:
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


def check(text: str) -> list[str]:
    """Return the list of problems found in the workflow text."""
    lines = text.splitlines()
    jobs = jobs_of(lines)
    return (
        trigger_problems(text)
        + publish_problems(jobs)
        + permission_problems(jobs)
        + pin_problems(lines)
    )


def main() -> None:
    """Run the check on the repository workflow and exit with its problems."""
    problems = check(WORKFLOW.read_text(encoding="utf-8"))
    for problem in problems:
        print(f"gate: ERROR: wheels.yml: {problem}", file=sys.stderr)
    if problems:
        sys.exit(1)
    print("wheels.yml: publish job, py-v* trigger and pins are as required")


if __name__ == "__main__":
    main()
