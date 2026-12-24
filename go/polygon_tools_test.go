package archgeom

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/arch-geom/internal/fixture"
)

// must returns the value of a call in a test, and panics when the call failed.
func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func toolRing[T Float](text string) [][2]T {
	var flat []T
	for _, s := range strings.Split(text, ",") {
		if s == "" {
			continue
		}
		v := must(strconv.ParseFloat(s, 64))
		flat = append(flat, T(v))
	}
	return pairs(flat)
}

func flatten[T Float](n int, ring [][2]T) []T {
	values := make([]T, 1, 1+2*len(ring))
	values[0] = T(n)
	for _, p := range ring {
		values = append(values, p[0], p[1])
	}
	return values
}

func triangleArea[T Float](v [][2]T, t [3]int) T {
	p, e := NewPolygonProps([][2]T{v[t[0]], v[t[1]], v[t[2]]})
	if e != nil {
		return T(math.NaN())
	}
	return p.Area
}

func runTool[T Float](kind string, ring [][2]T, rings []string) (values []T, err error) {
	switch kind {
	case "polygon_triangulate":
		var tris [][3]int
		tris, err = PolygonTriangulate(ring)
		var total T
		for _, tri := range tris {
			total += triangleArea(ring, tri)
		}
		values = []T{T(len(tris)), total}
	case "polygon_clip_half_plane":
		line := toolRing[T](rings[1])
		var out [][2]T
		out, err = PolygonClipHalfPlane(ring, line[0], line[1])
		values = flatten(len(out), out)
	case "polygon_clip_convex":
		var out [][2]T
		out, err = PolygonClipConvex(ring, toolRing[T](rings[1]))
		values = flatten(len(out), out)
	default:
		par := toolRing[T](rings[1])[0]
		var out [][2]T
		out, err = PolygonOffset(ring, par[0], par[1])
		values = flatten(len(out), out)
	}
	return
}

func replayTool[T Float](t *testing.T, name string) int {
	t.Helper()
	table, e := fixture.Read(repoPath(t, "tests/data/polygon_tools/"+name+".tsv"))
	replayAssert(t, e == nil, "read "+name)
	checked := 0
	for _, f := range table.Rows {
		rings := strings.Split(f[3], ";")
		ring := toolRing[T](rings[0])
		values, err := runTool(f[0], ring, rings)
		replayAssert(t, err == nil, f[0]+" "+f[2]+": "+errText(err))
		idx := must(strconv.Atoi(f[4]))
		o := must(strconv.ParseFloat(f[6], 64))
		scale := must(strconv.ParseFloat(f[7], 64))
		k := must(strconv.ParseFloat(f[8], 64))
		x := must(strconv.ParseFloat(f[9], 64))
		got := float64(values[idx])
		bound := k * float64(epsilon[T]()) * scale
		replayAssert(t, math.Abs(got-o) <= bound, f[0]+" "+f[2]+" O "+f[4])
		replayAssert(t, math.Abs(got-x) <= bound+math.Abs(o-x), f[0]+" "+f[2]+" X "+f[4])
		checked++
	}
	return checked
}

func errText(e error) string {
	if e == nil {
		return ""
	}
	return e.Error()
}

func TestPolygonToolsReplay(t *testing.T) {
	for _, name := range []string{"polygon_triangulate", "polygon_clip_half_plane", "polygon_clip_convex", "polygon_offset"} {
		n64 := replayTool[float64](t, name)
		n32 := replayTool[float32](t, name)
		replayAssert(t, n64 > 0 && n64 == n32, name+" rows")
	}
}

func TestPolygonToolsInvalidInput(t *testing.T) {
	square := [][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}
	bowtie := [][2]float64{{0, 0}, {4, 4}, {4, 0}, {0, 4}}
	var invalid *InvalidInputError
	_, e := PolygonTriangulate(bowtie)
	replayAssert(t, errors.As(e, &invalid) && invalid.Name == "vertices", "bowtie triangulate")
	_, e = PolygonClipHalfPlane(square, [2]float64{1, 1}, [2]float64{1, 1})
	replayAssert(t, errors.Is(e, ErrInvalidInput), "same line points")
	_, e = PolygonClipConvex(square, square[:2])
	replayAssert(t, errors.Is(e, ErrInvalidInput), "short clip")
	_, e = PolygonOffset(square, 1, 0.5)
	replayAssert(t, errors.Is(e, ErrInvalidInput), "miter limit below 1")
	_, e = PolygonOffset(square, -3, 2)
	replayAssert(t, errors.Is(e, ErrVanished) || errors.Is(e, ErrSelfIntersecting), "square collapses")
	ell := [][2]float64{{0, 0}, {4, 0}, {4, 1}, {1, 1}, {1, 4}, {0, 4}}
	_, e = PolygonClipHalfPlane(ell, [2]float64{0, 2}, [2]float64{4, 2})
	replayAssert(t, e == nil, "ell cut is one ring")
	u := [][2]float64{{0, 0}, {3, 0}, {3, 3}, {2, 3}, {2, 1}, {1, 1}, {1, 3}, {0, 3}}
	_, e = PolygonClipHalfPlane(u, [2]float64{0, 2}, [2]float64{3, 2})
	replayAssert(t, errors.Is(e, ErrDisconnected) || e == nil, "u cut")
}

func ExamplePolygonOffset() {
	ring, err := PolygonOffset([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}, -1.0, 2.0)
	fmt.Printf("ring=%v err=%v\n", ring, err)
	// Output: ring=[[1 1] [3 1] [3 3] [1 3]] err=<nil>
}

func ExamplePolygonClipHalfPlane() {
	ring, err := PolygonClipHalfPlane([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}, [2]float64{2, -1}, [2]float64{2, 5})
	fmt.Printf("ring=%v err=%v\n", ring, err)
	// Output: ring=[[0 0] [2 0] [2 4] [0 4]] err=<nil>
}

func ExamplePolygonClipConvex() {
	ring, err := PolygonClipConvex([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}, [][2]float64{{1, 1}, {5, 1}, {5, 5}, {1, 5}})
	fmt.Printf("ring=%v err=%v\n", ring, err)
	// Output: ring=[[4 1] [4 4] [1 4] [1 1]] err=<nil>
}

func ExamplePolygonTriangulate() {
	tris, err := PolygonTriangulate([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}})
	fmt.Printf("triangles=%v err=%v\n", tris, err)
	// Output: triangles=[[3 0 1] [1 2 3]] err=<nil>
}
