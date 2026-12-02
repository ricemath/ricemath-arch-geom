package archgeom

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
)

func TestModuleAndVersion(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-arch-geom-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "run", Reason: "must be positive"}
	notFinite := &NotFiniteError{}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNotFinite, "invalid input run: must be positive"},
		{notFinite, ErrNotFinite, ErrInvalidInput, "the result is not finite in the type"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New(tc.text)) {
			t.Fatalf("error contract: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	var gotFinite *NotFiniteError
	if !errors.As(fmt.Errorf("context: %w", notFinite), &gotFinite) {
		t.Fatal("not finite type lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function method case args index error o scale k x")
	for _, tc := range []struct {
		file string
		rows int
	}{{"cases.tsv", 731}, {"cases_f32.tsv", 703}} {
		table, err := fixture.Read("../tests/fixtures/" + tc.file)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: unexpected rows or columns", tc.file)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Fatalf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReadEdges(t *testing.T) {
	for _, tc := range []struct {
		text string
		bad  bool
	}{
		{"# comment\na\tb\n1\n", true},
		{"a\tb\n1\t2\t3\n", true},
		{"# comment\na\tb\n# ignored\n1\t\n", false},
		{"", true},
		{"# only comments\n", true},
	} {
		path := filepath.Join(t.TempDir(), "table.tsv")
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err != nil) != tc.bad {
			t.Fatalf("Read(%q): %v", tc.text, err)
		}
		if !tc.bad && (len(table.Rows) != 1 || table.Rows[0][1] != "") {
			t.Fatal("empty field lost")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		if (err != nil) != (field == "bad") || ok != (field != "-" && field != "bad") {
			t.Fatalf("Float(%q): %v %v", field, ok, err)
		}
		switch field {
		case "nan":
			if !math.IsNaN(v) {
				t.Fatal("NaN lost")
			}
		case "inf":
			if !math.IsInf(v, 1) {
				t.Fatal("positive infinity lost")
			}
		case "-inf":
			if !math.IsInf(v, -1) {
				t.Fatal("negative infinity lost")
			}
		case "1.25":
			if v != 1.25 {
				t.Fatal("finite value lost")
			}
		}
	}
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("list: %v %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("absent list")
	}
	for _, field := range []string{"bad", "1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list accepted: %q", field)
		}
	}
}
