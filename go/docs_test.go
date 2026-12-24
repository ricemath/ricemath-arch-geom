package archgeom

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// dedent removes the one tab of function-body indentation from every line.
func dedent(lines []string) string {
	out := make([]string, len(lines))
	for i, l := range lines {
		out[i] = strings.TrimPrefix(l, "\t")
	}
	return strings.Join(out, "\n")
}

// markedExample returns the marked code parts and the Output lines of example_test.go.
func markedExample(source string) (parts, outputs []string) {
	var cur []string
	mode := ""
	for _, l := range strings.Split(source, "\n") {
		trim := strings.TrimSpace(l)
		switch {
		case trim == "// docs:start":
			cur, mode = cur[:0], "code"
		case trim == "// docs:end":
			parts = append(parts, dedent(cur))
			mode = ""
		case strings.HasPrefix(l, "func Example"):
			mode = ""
		case trim == "// Output:":
			mode = "out"
		case mode == "code":
			cur = append(cur, l)
		case mode == "out" && strings.HasPrefix(trim, "// "):
			outputs = append(outputs, strings.TrimPrefix(trim, "// "))
		case mode == "out":
			mode = ""
		}
	}
	return parts, outputs
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	parts, outputs := markedExample(readDocFile(t, "example_test.go"))
	if len(parts) != 2 {
		t.Fatalf("want 2 marked parts, got %d", len(parts))
	}
	for _, p := range parts {
		if !strings.Contains(doc, "```go\n"+p+"\n```") {
			t.Errorf("a go block of docs/go.md does not hold the code:\n%s", p)
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	if !ok {
		t.Fatal("marker line missing")
	}
	block := regexp.MustCompile("(?s)^\\s*```text\n(.*?)\n```").FindStringSubmatch(after)
	if block == nil {
		t.Fatal("text block missing after the marker")
	}
	docLines := strings.Split(block[1], "\n")
	// The document shows the output of the two marked examples only.
	want := []string{outputs[0], outputs[len(outputs)-3], outputs[len(outputs)-2], outputs[len(outputs)-1]}
	if len(docLines) != len(want) {
		t.Fatalf("text block has %d lines, want %d", len(docLines), len(want))
	}
	for i := range want {
		if docLines[i] != want[i] {
			t.Errorf("output line %d of docs/go.md is %q, want %q", i+1, docLines[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	names := []string{
		"ArcFromChordRise", "ArcFromRadiusAngle", "PitchAngle", "PitchFromAngle", "SlopeFactor",
		"RafterLength", "NewPolygonProps", "PolygonVolumeUnderPlane", "PolygonWithHolesProps", "NewRampLayout",
		"NewRampCheck", "NewCurvedRampSlopes", "ResultantSlope", "NewHipValley", "HipValleyAtCorner",
		"RoofSurfaceArea", "GableEndArea", "NewShadowAngles", "OverhangShade", "OverhangProjection", "FinShade",
		"FiniteOverhangShade", "NewStairLayout", "NewStairCheck", "NewSpiralStairLayout", "PrismoidalVolume",
		"AverageEndAreaVolume", "FrustumVolume", "ConeFrustumVolume", "SphericalCapVolume", "GridVolume",
		"TruncatedPrismVolume",
	}
	if len(names) != 32 {
		t.Fatalf("name count %d", len(names))
	}
	for _, n := range names {
		if !strings.Contains(doc, "`"+n+"`") {
			t.Errorf("docs/go.md does not name %s", n)
		}
	}
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readDocFile(t, "README.md")
	pos := 0
	for _, h := range []string{
		"# archgeom, for Go\n", "**Languages:**",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Number types\n", "\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n",
	} {
		i := strings.Index(readme[pos:], h)
		if i < 0 {
			t.Fatalf("README.md lacks %q after byte %d, or it is out of order", h, pos)
		}
		pos += i + len(h)
	}
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	readme := readDocFile(t, "README.md")
	parts, outputs := markedExample(readDocFile(t, "example_test.go"))
	goBlock := regexp.MustCompile("(?s)```go\n(.*?)\n```").FindStringSubmatch(readme)
	if goBlock == nil {
		t.Fatal("go block missing in README.md")
	}
	lines := strings.Split(goBlock[1], "\n")
	start := -1
	for i, l := range lines {
		if l == "func main() {" {
			start = i + 1
		}
	}
	if start < 0 || lines[len(lines)-1] != "}" {
		t.Fatal("README.md go block has no func main")
	}
	if body := dedent(lines[start : len(lines)-1]); body != parts[0] {
		t.Errorf("README.md code differs from the first example:\n%s\nwant:\n%s", body, parts[0])
	}
	textBlock := regexp.MustCompile("(?s)```text\n(.*?)\n```").FindStringSubmatch(readme)
	if textBlock == nil {
		t.Fatal("text block missing in README.md")
	}
	got := strings.Split(textBlock[1], "\n")
	if len(got) != 1 {
		t.Fatalf("text block has %d lines, want 1", len(got))
	}
	if got[0] != outputs[0] {
		t.Errorf("README.md output line 1 is %q, want %q", got[0], outputs[0])
	}
}

func TestDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\[[^\[\]\n]*\]\(([^)]*)\)`)
	inline := regexp.MustCompile("`[^`]*`")
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(inline.ReplaceAllString(readDocFile(t, name), ""), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q is not https and not a file in go/", name, target)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(readDocFile(t, "CHANGELOG.md"))
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version of CHANGELOG.md is %v, want %s", m, Version)
	}
	if !strings.Contains(readDocFile(t, "CHANGELOG.md"), "go/v"+Version) {
		t.Error("CHANGELOG.md does not name the tag go/v" + Version)
	}
}

// The user page shows a local replacement until the module is released.
// Other module files must keep their published module path.
func TestDocsGoHoldsTheUncertainExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := readDocFile(t, "example_uncertain_test.go")
	_, rest, ok := strings.Cut(src, "// uncertain-docs:start\n")
	if !ok {
		t.Fatal("start marker missing")
	}
	body, _, ok := strings.Cut(rest, "\t// uncertain-docs:end")
	if !ok {
		t.Fatal("end marker missing")
	}
	code := dedent(strings.Split(strings.TrimRight(body, "\n"), "\n"))
	if !strings.Contains(doc, "```go\n"+code+"\n```") {
		t.Errorf("docs/go.md does not hold the uncertain example:\n%s", code)
	}
}

func TestNoReplaceLine(t *testing.T) {
	module := "ricemath.com/arch-geom"
	old := "github.com/ricemath/" + "ricemath-arch-geom-rust/go"
	re := regexp.MustCompile(`replace\s+` + regexp.QuoteMeta(module))
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" || e.Name() == "README.md" {
			continue
		}
		text := readDocFile(t, e.Name())
		if re.MatchString(text) || strings.Contains(text, old) {
			t.Errorf("%s names a replace line or the old path", e.Name())
		}
	}
}
