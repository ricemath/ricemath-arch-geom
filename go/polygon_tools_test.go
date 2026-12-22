package archgeom

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Given generated references, when both float types run, then O and X bounds hold.
func TestPolygonToolsReferences(t *testing.T) {
	polygonToolsReferences[float32](t)
	polygonToolsReferences[float64](t)
}
func polygonToolsReferences[T Float](t *testing.T) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "" { t.Skip("references are read in place from the repository") }
	for _, name := range []string{"polygon_triangulate", "polygon_clip_half_plane", "polygon_clip_convex"} {
		data, err := os.ReadFile("../tests/data/polygon_tools/" + name + ".tsv")
		if err != nil {
			t.Fatal(err)
		}
		checked := 0
		for _, line := range strings.Split(string(data), "\n") {
			if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
				continue
			}
			f := strings.Split(line, "\t")
			num := func(s string) float64 {
				v, e := strconv.ParseFloat(s, 64)
				if e != nil {
					t.Fatal(e)
				}
				return v
			}
			rings := make([][][2]T, 0)
			for _, text := range strings.Split(f[3], ";") {
				var ring [][2]T
				if text != "" {
					a := strings.Split(text, ",")
					for i := 0; i < len(a); i += 2 {
						ring = append(ring, [2]T{T(num(a[i])), T(num(a[i+1]))})
					}
				}
				rings = append(rings, ring)
			}
			var values []T
			var e error
			if name == "polygon_triangulate" {
				triangles := make([][3]int, 32)
				var n int
				n, e = PolygonTriangulate(rings[0], triangles, make([]int, 32))
				area := T(0)
				for _, tri := range triangles[:n] {
					p, pe := NewPolygonProps([][2]T{rings[0][tri[0]], rings[0][tri[1]], rings[0][tri[2]]})
					if pe != nil {
						t.Fatal(pe)
					}
					area += p.Area
				}
				values = []T{T(n), area}
			} else {
				out := make([][2]T, 32)
				var n int
				if name == "polygon_clip_half_plane" {
					n, e = PolygonClipHalfPlane(rings[0], rings[1][0], rings[1][1], out)
				} else {
					n, e = PolygonClipConvex(rings[0], rings[1], out, make([][2]T, 32), make([][2]T, 32))
				}
				values = []T{T(n)}
				for _, p := range out[:n] {
					values = append(values, p[0], p[1])
				}
			}
			if e != nil {
				t.Fatalf("%s: %v", line, e)
			}
			index, ie := strconv.Atoi(f[4])
			if ie != nil {
				t.Fatal(ie)
			}
			got, oracle, coarse := float64(values[index]), num(f[6]), num(f[9])
			bound := num(f[8]) * float64(epsilon[T]()) * num(f[7])
			if math.Abs(got-oracle) > bound || math.Abs(got-coarse) > bound+math.Abs(oracle-coarse) {
				t.Fatalf("%s: got %g", line, got)
			}
			checked++
		}
		if checked == 0 {
			t.Fatal("no references")
		}
	}
}

// Given invalid rings and buffers, when called, then errors preserve caller output.
func TestPolygonToolsErrors(t *testing.T) {
	v := [][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}
	out := make([][2]float64, 16)
	if _, e := PolygonTriangulate(v[:2], make([][3]int, 2), make([]int, 4)); !errors.Is(e, ErrInvalidInput) {
		t.Fatal(e)
	}
	if _, e := PolygonClipHalfPlane(v, [2]float64{}, [2]float64{}, out); !errors.Is(e, ErrInvalidInput) {
		t.Fatal(e)
	}
	if _, e := PolygonClipConvex(v, v[:2], out, out, out); !errors.Is(e, ErrInvalidInput) {
		t.Fatal(e)
	}
	var small *PolygonBufferError
	if _, e := PolygonTriangulate(v, nil, make([]int, 4)); !errors.As(e, &small) || small.Name != "output" || small.Needed != 2 {
		t.Fatal(e)
	}
	sentinel := [][2]float64{{99, 99}}
	if _, e := PolygonClipHalfPlane(v, [2]float64{2, -1}, [2]float64{2, 5}, sentinel); !errors.As(e, &small) || small.Needed != 4 || sentinel[0][0] != 99 {
		t.Fatal(e, sentinel)
	}
	if _, e := PolygonClipConvex(v, v, sentinel, make([][2]float64, 16), make([][2]float64, 16)); !errors.As(e, &small) || sentinel[0][0] != 99 {
		t.Fatal(e, sentinel)
	}
	u := [][2]float64{{0, 0}, {4, 0}, {4, 4}, {3, 4}, {3, 1}, {1, 1}, {1, 4}, {0, 4}}
	if _, e := PolygonClipHalfPlane(u, [2]float64{-1, 2}, [2]float64{5, 2}, out); !errors.Is(e, ErrPolygonDisconnected) {
		t.Fatal(e)
	}
	if n, e := PolygonClipHalfPlane(v, [2]float64{0, 0}, [2]float64{0, 1}, out); e != nil || n != 0 {
		t.Fatal(n, e)
	}
}

func ExamplePolygonTriangulate() {
	v := [][2]float64{{0, 0}, {2, 0}, {0, 2}}
	triangles := make([][3]int, 1)
	n, e := PolygonTriangulate(v, triangles, make([]int, 3))
	fmt.Println(n, triangles, e)
	out := make([][2]float64, 4)
	n, e = PolygonClipHalfPlane(v, [2]float64{3, 0}, [2]float64{3, 1}, out)
	fmt.Println(n, out[:n], e)
	n, e = PolygonClipConvex(v, v, out, make([][2]float64, 4), make([][2]float64, 4))
	fmt.Println(n, out[:n], e)
	// Output:
	// 1 [[0 1 2]] <nil>
	// 3 [[0 0] [2 0] [0 2]] <nil>
	// 3 [[0 0] [2 0] [0 2]] <nil>
}
