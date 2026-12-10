package archgeom

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

func TestLicenceFilesExistInModuleFolder(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s is empty", name)
		}
	}
}

func TestLicenceFilesEqualRootFiles(t *testing.T) {
	for _, name := range licenceFiles {
		root := repoFile(t, name)
		copyData, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !bytes.Equal(root, copyData) {
			t.Errorf("go/%s differs from the root file %s", name, name)
		}
	}
}
