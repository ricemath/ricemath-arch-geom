"""Gate check of the Java release files: java/pom.xml and .github/workflows/maven.yml.

Reads plain files only and makes no network call. Run from the repository root with
`python3 -I java/check_release.py`. Exits 1 with one line per problem.
"""

import pathlib
import re
import sys
import xml.etree.ElementTree as ET
from xml.parsers import expat

NS = "{http://maven.apache.org/POM/4.0.0}"
REQUIRED = ("groupId", "artifactId", "version", "name", "description", "url")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")


def parse_pom(text: str) -> ET.Element:
    """Parse the pom text with expat (no entity or network use) into an element tree."""
    builder = ET.TreeBuilder()
    parser = expat.ParserCreate(namespace_separator="}")

    def name(tag: str) -> str:
        return "{" + tag if "}" in tag else tag

    handlers = {
        "StartElementHandler": lambda tag, attrs: builder.start(name(tag), dict(attrs)),
        "EndElementHandler": lambda tag: builder.end(name(tag)),
        "CharacterDataHandler": builder.data,
    }
    for attr, handler in handlers.items():
        setattr(parser, attr, handler)
    is_final = True
    parser.Parse(text, is_final)
    return builder.close()


def pom_field_problems(root: ET.Element, cargo_version: str) -> list[str]:
    """Return the problems of the Central fields, the coordinates and the version."""

    def get(path: str) -> str:
        node = root.find(path)
        return (node.text or "").strip() if node is not None else ""

    found = [f"pom.xml has no {field}" for field in REQUIRED if not get(NS + field)]
    if get(NS + "groupId") != "com.ricemath" or get(NS + "artifactId") != "ricemath-arch-geom":
        found.append("pom.xml coordinates are not com.ricemath:ricemath-arch-geom")
    if get(NS + "version") != cargo_version:
        found.append(
            f"pom.xml version {get(NS + 'version')!r} is not Cargo.toml version {cargo_version!r}"
        )
    if not get(f"{NS}developers/{NS}developer/{NS}name"):
        found.append("pom.xml has no developer")
    if not get(f"{NS}scm/{NS}url") or not get(f"{NS}scm/{NS}connection"):
        found.append("pom.xml has no scm url and connection")
    return found


def pom_structure_problems(root: ET.Element) -> list[str]:
    """Return the problems of the licences, the dependencies and the plugins."""
    found: list[str] = []
    names = {(n.text or "").strip() for n in root.iterfind(f"{NS}licenses/{NS}license/{NS}name")}
    has_mit = any("MIT" in n for n in names)
    has_apache = any("Apache" in n for n in names)
    if len(names) != 2 or not has_mit or not has_apache:
        found.append("pom.xml must list the MIT and Apache-2.0 licences")
    if root.find(f"{NS}dependencies") is not None:
        found.append("pom.xml must have no dependency")
    plugins = "".join(a.text or "" for a in root.iter(NS + "artifactId"))
    found.extend(
        f"pom.xml has no {plugin}"
        for plugin in ("maven-source-plugin", "maven-javadoc-plugin")
        if plugin not in plugins
    )
    return found


def pom_problems(text: str, cargo_version: str) -> list[str]:
    """Return the problems of the pom text: not well formed, a field missing, a wrong version."""
    try:
        root = parse_pom(text)
    except (expat.ExpatError, ValueError) as error:
        return [f"pom.xml is not well formed: {error}"]
    return pom_field_problems(root, cargo_version) + pom_structure_problems(root)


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
        tag_test = "startsWith(github.ref, 'refs/tags/v')"
        if tag_test not in head or "github.event_name == 'push'" not in head:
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
    foreign = "steps:\n  - uses: ricemath/x/.github/workflows/a.yml@" + "a" * 40 + "\n"
    if not workflow_problems(foreign):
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
    workflow = pathlib.Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
    problems += workflow_problems(workflow)
    for problem in problems:
        print(f"gate: ERROR: {problem}", file=sys.stderr)
    if not problems:
        print("check_release: pom.xml and maven.yml are correct")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
