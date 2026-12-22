package archgeom

import (
	"errors"
	"fmt"
)

// ErrPolygonDisconnected means a cut cannot be represented by one strict simple ring.
var ErrPolygonDisconnected = errors.New("the cut has multiple components")

// PolygonBufferError reports a caller buffer's required element count, not bytes.
type PolygonBufferError struct {
	Name   string
	Needed int
}

func (e *PolygonBufferError) Error() string {
	return fmt.Sprintf("%s needs %d elements", e.Name, e.Needed)
}

func polygonCapacity(name string, actual, needed int) error {
	if actual < needed {
		return &PolygonBufferError{Name: name, Needed: needed}
	}
	return nil
}

func polygonCross[T Float](a, b, c [2]T) (T, error) {
	p, q := T((b[0]-a[0])*(c[1]-a[1])), T((b[1]-a[1])*(c[0]-a[0]))
	if e := finiteFields(p, q); e != nil {
		return 0, e
	}
	return finite(p - q)
}

func polygonBetween[T Float](a, b, p [2]T) bool {
	return T((p[0]-a[0])*(p[0]-b[0])) <= 0 && T((p[1]-a[1])*(p[1]-b[1])) <= 0
}

func polygonIntersects[T Float](a, b, c, d [2]T) (bool, error) {
	p, e := polygonCross(a, b, c)
	if e != nil {
		return false, e
	}
	q, e := polygonCross(a, b, d)
	if e != nil {
		return false, e
	}
	r, e := polygonCross(c, d, a)
	if e != nil {
		return false, e
	}
	s, e := polygonCross(c, d, b)
	if e != nil {
		return false, e
	}
	return (p == 0 && polygonBetween(a, b, c)) || (q == 0 && polygonBetween(a, b, d)) || (r == 0 && polygonBetween(c, d, a)) || (s == 0 && polygonBetween(c, d, b)) || ((p > 0) != (q > 0) && p != 0 && q != 0 && (r > 0) != (s > 0) && r != 0 && s != 0), nil
}

func polygonValidate[T Float](v [][2]T, name string) (T, error) {
	bad := func(reason string) (T, error) { return 0, &InvalidInputError{Name: name, Reason: reason} }
	if len(v) < 3 {
		return bad("needs at least three vertices")
	}
	for _, p := range v {
		for _, x := range p {
			if e := checkFinite(name, x); e != nil {
				return 0, e
			}
		}
	}
	area := T(0)
	for i, a := range v {
		b, c := v[(i+1)%len(v)], v[(i+2)%len(v)]
		turn, e := polygonCross(a, b, c)
		if e != nil {
			return 0, e
		}
		if turn == 0 {
			return bad("repeated or collinear vertices")
		}
		cross, e := polygonCross(v[0], a, b)
		if e != nil {
			return 0, e
		}
		area, e = finite(area + cross)
		if e != nil {
			return 0, e
		}
		for j := i + 1; j < len(v); j++ {
			if j == i+1 || (i == 0 && j+1 == len(v)) {
				continue
			}
			hit, e := polygonIntersects(a, b, v[j], v[(j+1)%len(v)])
			if e != nil {
				return 0, e
			}
			if hit {
				return bad("edges cross or touch")
			}
		}
	}
	if area == 0 {
		return bad("has zero area")
	}
	if area > 0 {
		return 1, nil
	}
	return -1, nil
}

func polygonEar[T Float](v [][2]T, active []int, tri [3]int, sign T) (bool, error) {
	a, b, c := v[tri[0]], v[tri[1]], v[tri[2]]
	turn, e := polygonCross(a, b, c)
	if e != nil {
		return false, e
	}
	if sign*turn <= 0 {
		return false, nil
	}
	for _, i := range active {
		if i == tri[0] || i == tri[1] || i == tri[2] {
			continue
		}
		p, e := polygonCross(a, b, v[i])
		if e != nil {
			return false, e
		}
		if sign*p < 0 {
			continue
		}
		q, e := polygonCross(b, c, v[i])
		if e != nil {
			return false, e
		}
		if sign*q < 0 {
			continue
		}
		r, e := polygonCross(c, a, v[i])
		if e != nil {
			return false, e
		}
		if sign*r >= 0 {
			return false, nil
		}
	}
	return true, nil
}

// PolygonTriangulate writes n-2 triples of zero-based original vertex indices.
// Coordinates use one length unit. Rings must be simple, finite and nonzero-area,
// with no closing duplicate, consecutive collinear vertices or touching edges.
// Either orientation is accepted. Scratch needs n indices; output needs n-2 triples.
// InvalidInputError and NotFiniteError match Rust; PolygonBufferError names short buffers.
// Only the returned prefix is a result. Buffers must not overlap input or each other.
func PolygonTriangulate[T Float](vertices [][2]T, output [][3]int, scratch []int) (int, error) {
	sign, e := polygonValidate(vertices, "vertices")
	if e != nil {
		return 0, e
	}
	n := len(vertices)
	if e := polygonCapacity("output", len(output), n-2); e != nil {
		return 0, e
	}
	if e := polygonCapacity("scratch", len(scratch), n); e != nil {
		return 0, e
	}
	for i := 0; i < n; i++ {
		scratch[i] = i
	}
	written := 0
	for count := n; count > 3; count-- {
		found := false
		for i := 0; i < count; i++ {
			tri := [3]int{scratch[(i+count-1)%count], scratch[i], scratch[(i+1)%count]}
			ear, e := polygonEar(vertices, scratch[:count], tri, sign)
			if e != nil {
				return 0, e
			}
			if !ear {
				continue
			}
			output[written] = tri
			written++
			copy(scratch[i:count-1], scratch[i+1:count])
			found = true
			break
		}
		if !found {
			return 0, &InvalidInputError{Name: "vertices", Reason: "no ear in working precision"}
		}
	}
	output[written] = [3]int{scratch[0], scratch[1], scratch[2]}
	return written + 1, nil
}

func polygonVisit[T Float](v [][2]T, a, b [2]T, emit func([2]T)) (int, error) {
	count := 0
	for i, p := range v {
		q := v[(i+1)%len(v)]
		dp, e := polygonCross(a, b, p)
		if e != nil {
			return 0, e
		}
		dq, e := polygonCross(a, b, q)
		if e != nil {
			return 0, e
		}
		if dp >= 0 {
			emit(p)
			count++
		}
		if (dp < 0 && dq > 0) || (dp > 0 && dq < 0) {
			denominator, e := finite(dp - dq)
			if e != nil {
				return 0, e
			}
			t, e := finite(dp / denominator)
			if e != nil {
				return 0, e
			}
			var point [2]T
			for j := range point {
				delta, e := finite(q[j] - p[j])
				if e != nil {
					return 0, e
				}
				product, e := finite(t * delta)
				if e != nil {
					return 0, e
				}
				point[j], e = finite(p[j] + product)
				if e != nil {
					return 0, e
				}
			}
			emit(point)
			count++
		}
	}
	return count, nil
}

func polygonCut[T Float](v [][2]T, a, b [2]T, out [][2]T, name string) (int, error) {
	count, e := polygonVisit(v, a, b, func([2]T) {})
	if e != nil {
		return 0, e
	}
	if count < 3 {
		return 0, nil
	}
	if e := polygonCapacity(name, len(out), count); e != nil {
		return 0, e
	}
	i := 0
	if _, e := polygonVisit(v, a, b, func(p [2]T) { out[i] = p; i++ }); e != nil {
		return 0, e
	}
	if _, e := polygonValidate(out[:count], "output"); e != nil {
		if errors.Is(e, ErrNotFinite) {
			return 0, e
		}
		return 0, ErrPolygonDisconnected
	}
	return count, nil
}

// PolygonClipHalfPlane retains the left side of lineStart -> lineEnd, including its boundary.
// Inputs follow PolygonTriangulate's ring rules and use one length unit; line points must
// be finite and distinct. Output preserves orientation; boundary-only contacts return zero.
// PolygonBufferError gives the exact output count before writes; ErrPolygonDisconnected
// rejects a split or non-strict output ring. Geometry errors use the existing error types.
// Other errors can change output. Only the returned prefix is a result; buffers must not alias.
func PolygonClipHalfPlane[T Float](vertices [][2]T, lineStart, lineEnd [2]T, output [][2]T) (int, error) {
	if _, e := polygonValidate(vertices, "vertices"); e != nil {
		return 0, e
	}
	for _, x := range lineStart {
		if e := checkFinite("line_start", x); e != nil {
			return 0, e
		}
	}
	for _, x := range lineEnd {
		if e := checkFinite("line_end", x); e != nil {
			return 0, e
		}
	}
	if lineStart == lineEnd {
		return 0, &InvalidInputError{Name: "line_end", Reason: "must differ from line_start"}
	}
	return polygonCut(vertices, lineStart, lineEnd, output, "output")
}

// PolygonClipConvex clips vertices against a strictly convex ring of either orientation.
// Coordinates, input rules and geometry errors follow PolygonClipHalfPlane. Provide disjoint
// buffers for output and two intermediate rings. Scratch buffer errors report the current
// cut's needed count; output errors report the final count. Output changes only on success.
// An intermediate split returns ErrPolygonDisconnected even if a later cut would discard it.
func PolygonClipConvex[T Float](vertices, clip [][2]T, output, scratchA, scratchB [][2]T) (int, error) {
	if _, e := polygonValidate(vertices, "vertices"); e != nil {
		return 0, e
	}
	sign, e := polygonValidate(clip, "clip")
	if e != nil {
		return 0, e
	}
	for i, a := range clip {
		cross, e := polygonCross(a, clip[(i+1)%len(clip)], clip[(i+2)%len(clip)])
		if e != nil {
			return 0, e
		}
		if sign*cross <= 0 {
			return 0, &InvalidInputError{Name: "clip", Reason: "must be strictly convex"}
		}
	}
	if e := polygonCapacity("scratch_a", len(scratchA), len(vertices)); e != nil {
		return 0, e
	}
	copy(scratchA, vertices)
	count := len(vertices)
	for i, a := range clip {
		if count == 0 {
			return 0, nil
		}
		b := clip[(i+1)%len(clip)]
		if sign < 0 {
			a, b = b, a
		}
		count, e = polygonCut(scratchA[:count], a, b, scratchB, "scratch_b")
		if e != nil {
			return 0, e
		}
		if e := polygonCapacity("scratch_a", len(scratchA), count); e != nil {
			return 0, e
		}
		copy(scratchA, scratchB[:count])
	}
	if e := polygonCapacity("output", len(output), count); e != nil {
		return 0, e
	}
	copy(output, scratchA[:count])
	return count, nil
}
