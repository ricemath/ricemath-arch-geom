package archgeom

import (
	"context"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"
)

// Given the user page, run every Go example and compare its printed output.
func TestUserPageExamples(t *testing.T) {
	page := strings.Split(readDocFile(t, "README.md"), "\n## Technical notes\n")[0]
	blocks := regexp.MustCompile("(?ms)^ *```go\\n(.*?\\n) *```\\n\\s*```text\\n(.*?\\n) *```").FindAllStringSubmatch(page, -1)
	allCode := regexp.MustCompile("(?m)^ *```go$").FindAllString(page, -1)
	if len(blocks) == 0 || len(blocks) != len(allCode) {
		t.Fatalf("%d runnable examples, %d Go blocks", len(blocks), len(allCode))
	}
	var source, expected strings.Builder
	source.WriteString("package main\nimport (\"fmt\"; \"errors\"; archgeom \"ricemath.com/arch-geom\")\nfunc main() {\n")
	for i, block := range blocks {
		code := unindentBlock(block[1])
		if strings.HasPrefix(code, "package main\n") {
			_, body, ok := strings.Cut(code, "func main() {\n")
			if !ok {
				t.Fatalf("example %d has no main function", i+1)
			}
			code = strings.TrimSuffix(strings.TrimSpace(body), "}")
		}
		fmt.Fprintf(&source, "{\n%s\n}\n", code)
		expected.WriteString(unindentBlock(block[2]))
	}
	source.WriteString("}\n")
	dir, err := os.MkdirTemp(".", ".page-example-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Error(rmErr)
		}
	})
	path := filepath.Join(dir, "main.go")
	if err = os.WriteFile(path, []byte(source.String()), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, "go", "run", "-p=2", "main.go")
	cmd.Dir = dir
	output, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("page examples: %v\n%s", err, output)
	}
	if string(output) != expected.String() {
		t.Errorf("page output:\n%s\nwant:\n%s", output, expected.String())
	}
}

func unindentBlock(block string) string {
	lines := strings.Split(block, "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "  ")
	}
	return strings.Join(lines, "\n")
}
