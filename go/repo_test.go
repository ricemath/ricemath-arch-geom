package archgeom

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of a repository file or folder. rel is a path from the repository
// root, the parent folder of go/. When the path does not exist (a copy of go/ alone), the test
// is skipped, or it fails when RICEMATH_REPO_TESTS is 1.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads a file of the repository, with the rules of repoPath.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir returns a folder of the repository, with the rules of repoPath.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

func TestRepoDirListsTheDataFolder(t *testing.T) {
	entries, err := fs.ReadDir(repoDir(t, "tests/data"), ".")
	if err != nil || len(entries) == 0 {
		t.Fatalf("tests/data: %v", err)
	}
}
