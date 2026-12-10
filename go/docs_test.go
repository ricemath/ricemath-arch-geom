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
