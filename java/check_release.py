"""Gate check of the Java release files: java/pom.xml and .github/workflows/maven.yml.

Reads plain files only and makes no network call. Run from the repository root with
`python3 -I java/check_release.py`. Exits 1 with one line per problem.
"""

import pathlib
import re
import sys
import xml.etree.ElementTree as ET

NS = "{http://maven.apache.org/POM/4.0.0}"
REQUIRED = ("groupId", "artifactId", "version", "name", "description", "url")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")


def pom_problems(text: str, cargo_version: str) -> list[str]:
    """Return the problems of the pom text: not well formed, a Central field missing, a wrong version."""
    try:
        parser = ET.XMLParser()
        parser.feed(text)
        root = parser.close()
    except ET.ParseError as error:
        return [f"pom.xml is not well formed: {error}"]
    found: list[str] = []

    def get(path: str) -> str:
        node = root.find(path)
        return (node.text or "").strip() if node is not None else ""

    for field in REQUIRED:
        if not get(NS + field):
            found.append(f"pom.xml has no {field}")
    if get(NS + "groupId") != "com.ricemath" or get(NS + "artifactId") != "ricemath-arch-geom":
        found.append("pom.xml coordinates are not com.ricemath:ricemath-arch-geom")
    if get(NS + "version") != cargo_version:
        found.append(f"pom.xml version {get(NS + 'version')!r} is not Cargo.toml version {cargo_version!r}")
    names = {(n.text or "").strip() for n in root.iterfind(f"{NS}licenses/{NS}license/{NS}name")}
    if len(names) != 2 or not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
        found.append("pom.xml must list the MIT and Apache-2.0 licences")
    if not get(f"{NS}developers/{NS}developer/{NS}name"):
        found.append("pom.xml has no developer")
    if not get(f"{NS}scm/{NS}url") or not get(f"{NS}scm/{NS}connection"):
        found.append("pom.xml has no scm url and connection")
    if root.find(f"{NS}dependencies") is not None:
        found.append("pom.xml must have no dependency")
    plugins = "".join(a.text or "" for a in root.iter(NS + "artifactId"))
    for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
        if plugin not in plugins:
            found.append(f"pom.xml has no {plugin}")
    return found


def workflow_problems(text: str) -> list[str]:
    """Return the problems of the maven.yml text: tag rule, pins and foreign workflows."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if action.startswith("ricemath/"):
            found.append(f"maven.yml:{number}: uses a workflow of another repository: {action}")
        if not re.fullmatch(r"[^@]+@[0-9a-f]{40}", action):
            found.append(f"maven.yml:{number}: {action} is not pinned to a full commit id")
    if "tags: ['v*']" not in text:
        found.append("maven.yml must start on a v* tag")
    publish = text.split("\n  publish:\n", 1)
    if len(publish) != 2:
        found.append("maven.yml has no publish job")
    else:
        head = publish[1].split("\n    steps:", 1)[0]
        if "startsWith(github.ref, 'refs/tags/v')" not in head or "github.event_name == 'push'" not in head:
            found.append("the publish job must run only on a push of a v* tag")
        if "environment: maven-central" not in head:
            found.append("the publish job must use the environment maven-central")
        if text.count("startsWith(github.ref, 'refs/tags/v')") != 1:
            found.append("only the publish job may test for the tag")
    return found


def self_test() -> list[str]:
    """Return the failures of the rules on known bad text (empty when they work)."""
    failures = []
    if not pom_problems("<project>", "1"):
        failures.append("a pom that is not well formed was accepted")
    if not workflow_problems("steps:\n  - uses: actions/checkout@v4\n"):
        failures.append("an unpinned action was accepted")
    if not workflow_problems("steps:\n  - uses: ricemath/x/.github/workflows/a.yml@" + "a" * 40 + "\n"):
        failures.append("a workflow of another repository was accepted")
    return failures


def main() -> int:
    """Check the real files."""
    failures = self_test()
    cargo = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
    version = re.search(r'^version = "([^"]*)"', cargo, re.MULTILINE)
    problems = failures + (
        pom_problems(pathlib.Path("java/pom.xml").read_text(encoding="utf-8"), version.group(1))
        if version
        else ["Cargo.toml has no version"]
    )
    problems += workflow_problems(pathlib.Path(".github/workflows/maven.yml").read_text(encoding="utf-8"))
    for problem in problems:
        print(f"gate: ERROR: {problem}", file=sys.stderr)
    if not problems:
        print("check_release: pom.xml and maven.yml are correct")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
