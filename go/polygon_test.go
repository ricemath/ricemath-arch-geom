package archgeom

import (
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
)

func polygonValues[T Float](p PolygonProps[T]) []T {
	return []T{p.Area, p.SignedArea, p.Perimeter, p.Cx, p.Cy}
}

func polygonVertices[T Float](a []T) (v [][2]T) {
	for i := 0; i+1 < len(a); i += 2 {
		v = append(v, [2]T{a[i], a[i+1]})
	}
	return
}
func TestPolygonPropsReplay(t *testing.T) { polygonReplay[float64](t); polygonReplay[float32](t) }
func polygonReplay[T Float](t *testing.T) {
	for _, holes := range []bool{false, true} {
		r := replay(t, "polygon_props", "-", func(a []T) ([]T, error) {
			v := polygonVertices(a)
			p, e := NewPolygonProps(v)
			if holes && e == nil {
				p, e = PolygonWithHolesProps(v, nil)
			}
			return polygonValues(p), e
		})
		rows, errs := 75, 5
		if is32[T]() {
			rows, errs = 67, 7
		}
		t.Logf("polygon props, no holes=%v %T: %+v", holes, T(0), r)
		replayAssert(t, r.rows == rows && r.errorRows == errs, "polygon counts")
	}
	r := replay(t, "polygon_volume_under_plane", "-", func(a []T) ([]T, error) {
		v, e := PolygonVolumeUnderPlane(polygonVertices(a[3:]), a[0], a[1], a[2])
		return []T{v}, e
	})
	t.Logf("polygon volume %T: %+v", T(0), r)
	replayAssert(t, r.rows == 12 && r.errorRows == 5, "volume counts")
}

func TestPolygonWithHolesPropsGeneratedRows(t *testing.T) {
	holesReplay[float64](t)
	holesReplay[float32](t)
}

func holesReplay[T Float](t *testing.T) {
	name := "polygon_holes.tsv"
	if is32[T]() {
		name = "polygon_holes_f32.tsv"
	}
	table, e := fixture.Read("../tests/data/" + name)
	replayAssert(t, e == nil, fmt.Sprint(e))
	var r replayReport
	for _, f := range table.Rows {
		var rings [][][2]T
		for _, text := range strings.Split(f[3], ";") {
			var a []T
			for _, s := range strings.FieldsFunc(text, func(r rune) bool { return r == ',' }) {
				a = append(a, fromF64[T](fixtureNumber(t, s)))
			}
			rings = append(rings, polygonVertices(a))
		}
		p, e := PolygonWithHolesProps(rings[0], rings[1:])
		r.rows++
		if f[5] != "-" {
			r.errorRows++
			replayAssert(t, replayErrorMatches(f[5], e), fmt.Sprint(f, e))
			continue
		}
		replayAssert(t, e == nil, fmt.Sprint(f, e))
		i, e := strconv.Atoi(f[4])
		replayAssert(t, e == nil, fmt.Sprint(e))
		c := replayCase{index: i, oracle: fixtureNumber(t, f[6]), scale: fixtureNumber(t, f[7]), k: fixtureNumber(t, f[8]), x: fixtureNumber(t, f[9])}
		replayAssert(t, len(checkReplayValue(c, polygonValues(p), &r)) == 0, fmt.Sprint(f, p))
	}
	t.Logf("holes %T: %+v", T(0), r)
	replayAssert(t, r.rows == 32 && r.errorRows == 7 && r.xRows == 25, "holes counts")
}

func polygonClose(t *testing.T, a, b float64) {
	t.Helper()
	replayAssert(t, abs(a-b) <= 16*epsilon[float64]()*math.Max(abs(a), abs(b)), fmt.Sprintf("got %g want %g", a, b))
}

func polygonTransform(v [][2]float64, scale, dx, dy float64) (w [][2]float64) {
	for _, p := range v {
		w = append(w, [2]float64{p[0]*scale + dx, p[1]*scale + dy})
	}
	return
}

func TestPolygonPropsShiftReverseScaleAndPlane(t *testing.T) {
	v := [][2]float64{{0, 0}, {6, 0}, {6, 2}, {2, 2}, {2, 5}, {0, 5}}
	a, e := NewPolygonProps(v)
	replayAssert(t, e == nil, fmt.Sprint(e))
	rev := slices.Clone(v)
	slices.Reverse(rev)
	for i, w := range [][][2]float64{polygonTransform(v, 1, 1000003, -2000009), rev, polygonTransform(v, 3, 0, 0), append(slices.Clone(v), v[0])} {
		b, e := NewPolygonProps(w)
		replayAssert(t, e == nil, fmt.Sprint(e))
		want := [][]float64{{a.Area, a.SignedArea, a.Perimeter, a.Cx + 1000003, a.Cy - 2000009}, {a.Area, -a.SignedArea, a.Perimeter, a.Cx, a.Cy}, {9 * a.Area, 9 * a.SignedArea, 3 * a.Perimeter, 3 * a.Cx, 3 * a.Cy}, polygonValues(a)}[i]
		for j, x := range polygonValues(b) {
			polygonClose(t, x, want[j])
		}
	}
	for _, z := range []float64{2.5, -2, 0} {
		n, e := PolygonVolumeUnderPlane(v, z, 0, 0)
		replayAssert(t, e == nil, fmt.Sprint(e))
		polygonClose(t, n, a.Area*z)
	}
	for _, w := range [][][2]float64{v, rev} {
		n, e := PolygonVolumeUnderPlane(w, 1.5, -.125, .25)
		replayAssert(t, e == nil, fmt.Sprint(e))
		polygonClose(t, n, a.Area*(1.5-.125*a.Cx+.25*a.Cy))
	}
	p, e := NewPolygonProps([][2]float32{{0, 0}, {1, 0}, {1, 1}, {0, 1}})
	replayAssert(t, e == nil && abs(p.Area-1) <= 16*epsilon[float32]() && abs(p.Perimeter-4) <= 64*epsilon[float32](), "unit square")
}

func TestPolygonWithHolesPropsProperties(t *testing.T) {
	o := [][2]float64{{0, 0}, {10, 0}, {10, 10}, {0, 10}}
	h := [][2]float64{{1, 1}, {3, 1}, {1, 4}}
	k := polygonTransform(h, 1, 5, 5)
	a, e := PolygonWithHolesProps(o, [][][2]float64{h, k})
	replayAssert(t, e == nil, fmt.Sprint(e))
	outer, _ := NewPolygonProps(o)
	hp, _ := NewPolygonProps(h)
	kp, _ := NewPolygonProps(k)
	polygonClose(t, a.Area, outer.Area-hp.Area-kp.Area)
	no, e := PolygonWithHolesProps(o, nil)
	replayAssert(t, e == nil && no == outer, "no holes")
	rev := slices.Clone(o)
	slices.Reverse(rev)
	rh := slices.Clone(h)
	slices.Reverse(rh)
	for i, rings := range [][][][2]float64{{o, k, h}, {polygonTransform(o, 1, 3e9, -3e9), polygonTransform(h, 1, 3e9, -3e9), polygonTransform(k, 1, 3e9, -3e9)}, {rev, rh, k}} {
		b, e := PolygonWithHolesProps(rings[0], rings[1:])
		replayAssert(t, e == nil, fmt.Sprint(e))
		want := [][]float64{polygonValues(a), {a.Area, a.SignedArea, a.Perimeter, a.Cx + 3e9, a.Cy - 3e9}, {a.Area, -a.SignedArea, a.Perimeter, a.Cx, a.Cy}}[i]
		for j, x := range polygonValues(b) {
			polygonClose(t, x, want[j])
		}
	}
}

func TestNewPolygonPropsBadInputs(t *testing.T) {
	n := math.NaN()
	v := [][2]float64{{0, 0}, {1, 0}, {0, 1}}
	line := [][2]float64{{0, 0}, {1, 1}, {2, 2}}
	for _, w := range [][][2]float64{nil, v[:1], v[:2], {{0, 0}, {1, 0}, {n, 1}}, line, {{0, 0}, {math.Inf(1), 0}, {0, 1}}} {
		_, e := NewPolygonProps(w)
		replayAssert(t, replayErrorMatches("InvalidInput:vertices", e), "invalid vertices")
		_, e = PolygonVolumeUnderPlane(w, n, 0, 0)
		replayAssert(t, replayErrorMatches("InvalidInput:vertices", e), "vertices before coefficients")
	}
	for i, name := range []string{"z0", "gx", "gy"} {
		a := []float64{1, 0, 0}
		a[i] = n
		_, e := PolygonVolumeUnderPlane(v, a[0], a[1], a[2])
		replayAssert(t, replayErrorMatches("InvalidInput:"+name, e), name)
	}
	for _, c := range []struct {
		o    [][2]float64
		h    [][][2]float64
		name string
	}{{line, nil, "outer"}, {v, [][][2]float64{line}, "holes"}, {v, [][][2]float64{v}, "holes"}} {
		_, e := PolygonWithHolesProps(c.o, c.h)
		replayAssert(t, replayErrorMatches("InvalidInput:"+c.name, e), c.name)
	}
	huge := float32(0x1p67)
	_, e := NewPolygonProps([][2]float32{{0, 0}, {huge, 0}, {huge, huge}, {0, huge}})
	replayAssert(t, replayErrorMatches("NotFinite", e), "overflow")
}
