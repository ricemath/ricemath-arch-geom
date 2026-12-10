package archgeom

import (
	"bytes"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

func TestLicenceFilesExistInModuleFolder(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := os.ReadFile(name)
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
		copyData, err := os.ReadFile(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !bytes.Equal(root, copyData) {
			t.Errorf("go/%s differs from the root file %s", name, name)
		}
	}
}
