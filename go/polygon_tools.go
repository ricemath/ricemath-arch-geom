package archgeom

import "errors"

// Errors of the polygon tools. Geometry failures use InvalidInputError and NotFiniteError.
// Go functions allocate their results, so there is no buffer-too-small error.
var (
	// ErrDisconnected means a cut has several components; one ring cannot hold them.
	ErrDisconnected = errors.New("the cut has multiple components")
	// ErrVanished means an edge of an offset ring reverses or shrinks to a point.
	ErrVanished = errors.New("the offset polygon vanished")
	// ErrSelfIntersecting means an offset ring crosses itself, splits, or is not inside or around the input.
	ErrSelfIntersecting = errors.New("the offset polygon crosses itself or splits")
)

func cross2[T Float](a, b, c [2]T) (T, error) {
	p, e := finite(T(T(b[0]-a[0]) * T(c[1]-a[1])))
	if e != nil {
		return 0, e
	}
	q, e := finite(T(T(b[1]-a[1]) * T(c[0]-a[0])))
	if e != nil {
		return 0, e
	}
	return finite(p - q)
}

func between[T Float](a, b, p [2]T) bool {
	return T(T(p[0]-a[0])*T(p[0]-b[0])) <= 0 && T(T(p[1]-a[1])*T(p[1]-b[1])) <= 0
}

func segmentsMeet[T Float](a, b, c, d [2]T) (bool, error) {
	var v [4]T
	for i, t := range [4][3][2]T{{a, b, c}, {a, b, d}, {c, d, a}, {c, d, b}} {
		x, e := cross2(t[0], t[1], t[2])
		if e != nil {
			return false, e
		}
		v[i] = x
	}
	p, q, r, s := v[0], v[1], v[2], v[3]
	return (p == 0 && between(a, b, c)) || (q == 0 && between(a, b, d)) ||
		(r == 0 && between(c, d, a)) || (s == 0 && between(c, d, b)) ||
		((p > 0) != (q > 0) && p != 0 && q != 0 && (r > 0) != (s > 0) && r != 0 && s != 0), nil
}

// validateRing checks a simple ring and returns +1 for counterclockwise, -1 for clockwise.
func validateRing[T Float](v [][2]T, name string) (T, error) {
	n := len(v)
	if n < 3 {
		return 0, &InvalidInputError{Name: name, Reason: "needs at least three vertices"}
	}
	for _, p := range v {
		for _, x := range p {
			if e := checkFinite(name, x); e != nil {
				return 0, e
			}
		}
	}
	var area T
	for i := range v {
		a, b, c := v[i], v[(i+1)%n], v[(i+2)%n]
		x, e := cross2(a, b, c)
		if e != nil {
			return 0, e
		}
		if x == 0 {
			return 0, &InvalidInputError{Name: name, Reason: "repeated or collinear vertices"}
		}
		w, e := cross2(v[0], a, b)
		if e != nil {
			return 0, e
		}
		if area, e = finite(area + w); e != nil {
			return 0, e
		}
		for j := i + 1; j < n; j++ {
			if j == i+1 || (i == 0 && j+1 == n) {
				continue
			}
			meet, e := segmentsMeet(a, b, v[j], v[(j+1)%n])
			if e != nil {
				return 0, e
			}
			if meet {
				return 0, &InvalidInputError{Name: name, Reason: "edges cross or touch"}
			}
		}
	}
	if area == 0 {
		return 0, &InvalidInputError{Name: name, Reason: "has zero area"}
	}
	if area > 0 {
		return 1, nil
	}
	return -1, nil
}

// PolygonTriangulate splits a simple ring into len(vertices)-2 triangles by ear clipping.
// Each triangle holds three vertex indices (counts, no unit); coordinates share one length unit.
// The ring has at least three finite vertices, either orientation, no collinear neighbors,
// no closing duplicate and no crossing or touching edges; otherwise InvalidInputError names
// vertices. NotFiniteError reports overflow. Predicates compare computed determinants with zero.
func PolygonTriangulate[T Float](vertices [][2]T) ([][3]int, error) {
	sign, e := validateRing(vertices, "vertices")
	if e != nil {
		return nil, e
	}
	n := len(vertices)
	active := make([]int, n)
	for i := range active {
		active[i] = i
	}
	out := make([][3]int, 0, n-2)
	for len(active) > 3 {
		count, found := len(active), false
		for i := 0; i < count && !found; i++ {
			tri := [3]int{active[(i+count-1)%count], active[i], active[(i+1)%count]}
			ok, e := isEar(vertices, active, tri, sign)
			if e != nil {
				return nil, e
			}
			if ok {
				out = append(out, tri)
				active = append(active[:i], active[i+1:]...)
				found = true
			}
		}
		if !found {
			return nil, &InvalidInputError{Name: "vertices", Reason: "no ear in working precision"}
		}
	}
	return append(out, [3]int{active[0], active[1], active[2]}), nil
}

func isEar[T Float](v [][2]T, active []int, t [3]int, sign T) (bool, error) {
	pa, pb, pc := v[t[0]], v[t[1]], v[t[2]]
	x, e := cross2(pa, pb, pc)
	if e != nil {
		return false, e
	}
	if T(sign*x) <= 0 {
		return false, nil
	}
	for _, i := range active {
		if i == t[0] || i == t[1] || i == t[2] {
			continue
		}
		in := true
		for _, s := range [3][2][2]T{{pa, pb}, {pb, pc}, {pc, pa}} {
			d, e := cross2(s[0], s[1], v[i])
			if e != nil {
				return false, e
			}
			if T(sign*d) < 0 {
				in = false
				break
			}
		}
		if in {
			return false, nil
		}
	}
	return true, nil
}

func clipRing[T Float](v [][2]T, a, b [2]T) ([][2]T, error) {
	var out [][2]T
	for i, p := range v {
		q := v[(i+1)%len(v)]
		dp, e := cross2(a, b, p)
		if e != nil {
			return nil, e
		}
		dq, e := cross2(a, b, q)
		if e != nil {
			return nil, e
		}
		if dp >= 0 {
			out = append(out, p)
		}
		if (dp < 0 && dq > 0) || (dp > 0 && dq < 0) {
			diff, e := finite(dp - dq)
			if e != nil {
				return nil, e
			}
			t, e := finite(dp / diff)
			if e != nil {
				return nil, e
			}
			pt := [2]T{}
			for k := range pt {
				step, e := finite(T(t * T(q[k]-p[k])))
				if e != nil {
					return nil, e
				}
				if pt[k], e = finite(p[k] + step); e != nil {
					return nil, e
				}
			}
			out = append(out, pt)
		}
	}
	if len(out) < 3 {
		return nil, nil
	}
	if _, e := validateRing(out, "output"); e != nil {
		var nf *NotFiniteError
		if errors.As(e, &nf) {
			return nil, e
		}
		return nil, ErrDisconnected
	}
	return out, nil
}

// PolygonClipHalfPlane keeps the part of a simple ring left of the line lineStart to lineEnd (the line is kept).
// All coordinates share one length unit; the ring follows the rules of PolygonTriangulate and the
// two line points must be finite and differ. The result keeps the orientation; a boundary-only
// contact gives an empty result. InvalidInputError names the bad argument; ErrDisconnected
// reports a cut with several components; NotFiniteError reports overflow.
func PolygonClipHalfPlane[T Float](vertices [][2]T, lineStart, lineEnd [2]T) ([][2]T, error) {
	if _, e := validateRing(vertices, "vertices"); e != nil {
		return nil, e
	}
	for _, c := range []struct {
		name string
		p    [2]T
	}{{"line_start", lineStart}, {"line_end", lineEnd}} {
		for _, x := range c.p {
			if e := checkFinite(c.name, x); e != nil {
				return nil, e
			}
		}
	}
	if lineStart == lineEnd {
		return nil, &InvalidInputError{Name: "line_end", Reason: "must differ from line_start"}
	}
	return clipRing(vertices, lineStart, lineEnd)
}

// PolygonClipConvex clips a simple ring against a strictly convex ring of either orientation.
// All coordinates share one length unit. An empty or boundary-only result is empty. Errors are those
// of PolygonClipHalfPlane; a nonconvex clip gives InvalidInputError naming clip. A disconnected
// intermediate cut gives ErrDisconnected even if a later cut would remove a component.
func PolygonClipConvex[T Float](vertices, clip [][2]T) ([][2]T, error) {
	if _, e := validateRing(vertices, "vertices"); e != nil {
		return nil, e
	}
	sign, e := validateRing(clip, "clip")
	if e != nil {
		return nil, e
	}
	m := len(clip)
	for i := range clip {
		x, ce := cross2(clip[i], clip[(i+1)%m], clip[(i+2)%m])
		if ce != nil {
			return nil, ce
		}
		if T(sign*x) <= 0 {
			return nil, &InvalidInputError{Name: "clip", Reason: "must be strictly convex"}
		}
	}
	cur := append([][2]T(nil), vertices...)
	for i := range clip {
		if len(cur) == 0 {
			return nil, nil
		}
		a, b := clip[i], clip[(i+1)%m]
		if sign < 0 {
			a, b = b, a
		}
		if cur, e = clipRing(cur, a, b); e != nil {
			return nil, e
		}
	}
	return cur, nil
}

// PolygonOffset moves every edge of a simple ring by distance (positive outward, negative inward,
// zero copies) and joins edges with miters. All lengths share one unit; miterLimit is dimensionless
// and at least 1. Where offset lines diverge, a tip farther than miterLimit*|distance| from the
// vertex is replaced by two bevel points, so the result has len(vertices) to 2*len(vertices) points.
// The input orientation is kept. InvalidInputError covers bad input and a limit below 1;
// ErrVanished means an edge reverses or shrinks to a point; ErrSelfIntersecting means the result
// crosses itself, splits, or is not inside (inward) or around (outward) the input; NotFiniteError
// reports overflow.
func PolygonOffset[T Float](vertices [][2]T, distance, miterLimit T) ([][2]T, error) {
	sign, e := validateRing(vertices, "vertices")
	if e != nil {
		return nil, e
	}
	if e := checkFinite("distance", distance); e != nil {
		return nil, e
	}
	if e := checkFinite("miter_limit", miterLimit); e != nil {
		return nil, e
	}
	if miterLimit < 1 {
		return nil, &InvalidInputError{Name: "miter_limit", Reason: "must be at least 1"}
	}
	n := len(vertices)
	corners := make([]offsetPair[T], n)
	var ring [][2]T
	for i := range vertices {
		first, second, e := offsetCorner(vertices, i, sign, distance, miterLimit)
		if e != nil {
			return nil, e
		}
		corners[i] = offsetPair[T]{first, second}
		ring = append(ring, first)
		if second != nil {
			ring = append(ring, *second)
		}
	}
	if distance == 0 {
		return ring, nil
	}
	if e := checkAlong(vertices, corners); e != nil {
		return nil, e
	}
	if e := checkPlacement(vertices, ring, sign, distance); e != nil {
		return nil, e
	}
	return ring, nil
}

type offsetPair[T Float] struct {
	first  [2]T
	second *[2]T
}

func checkAlong[T Float](vertices [][2]T, corners []offsetPair[T]) error {
	n := len(vertices)
	for i := range vertices {
		start := corners[i].first
		if corners[i].second != nil {
			start = *corners[i].second
		}
		next := corners[(i+1)%n].first
		a, b := vertices[i], vertices[(i+1)%n]
		along, e := finite(T(T(next[0]-start[0])*T(b[0]-a[0])) + T(T(next[1]-start[1])*T(b[1]-a[1])))
		if e != nil {
			return e
		}
		if along <= 0 {
			return ErrVanished
		}
	}
	return nil
}

func checkPlacement[T Float](vertices, ring [][2]T, sign, distance T) error {
	s, e := validateRing(ring, "output")
	if e != nil {
		var nf *NotFiniteError
		if errors.As(e, &nf) {
			return e
		}
		return ErrSelfIntersecting
	}
	if s != sign {
		return ErrSelfIntersecting
	}
	placed := true
	if distance < 0 {
		for _, p := range ring {
			in, e := insideRing(vertices, p)
			if e != nil {
				return e
			}
			placed = placed && in
		}
	} else {
		for _, p := range vertices {
			in, e := insideRing(ring, p)
			if e != nil {
				return e
			}
			placed = placed && in
		}
	}
	if !placed {
		return ErrSelfIntersecting
	}
	return nil
}

func unitNormal[T Float](a, b [2]T, sign T) ([2]T, error) {
	dx, e := finite(b[0] - a[0])
	if e != nil {
		return [2]T{}, e
	}
	dy, e := finite(b[1] - a[1])
	if e != nil {
		return [2]T{}, e
	}
	length, e := finite(hypot(dx, dy))
	if e != nil {
		return [2]T{}, e
	}
	x, e := finite(T(sign*dy) / length)
	if e != nil {
		return [2]T{}, e
	}
	y, e := finite(T(-sign*dx) / length)
	return [2]T{x, y}, e
}

func offsetCorner[T Float](v [][2]T, i int, sign, d, limit T) (first [2]T, second *[2]T, err error) {
	n := len(v)
	a, p, b := v[(i+n-1)%n], v[i], v[(i+1)%n]
	n1, err := unitNormal(a, p, sign)
	if err != nil {
		return
	}
	n2, err := unitNormal(p, b, sign)
	if err != nil {
		return
	}
	c, err := finite(T(n1[0]*n2[0]) + T(n1[1]*n2[1]))
	if err != nil {
		return
	}
	turn, err := cross2(a, p, b)
	if err != nil {
		return
	}
	gap := T(T(d*sign)*turn) > 0
	onePlus := 1 + c
	if gap && 2 > T(T(limit*limit)*onePlus) {
		var f, s [2]T
		for k := range f {
			if f[k], err = finite(p[k] + T(d*n1[k])); err != nil {
				return
			}
			if s[k], err = finite(p[k] + T(d*n2[k])); err != nil {
				return
			}
		}
		return f, &s, nil
	}
	k, err := finite(d / onePlus)
	if err != nil {
		return
	}
	for j := range first {
		if first[j], err = finite(p[j] + T(k*(n1[j]+n2[j]))); err != nil {
			return
		}
	}
	return first, nil, nil
}

func insideRing[T Float](ring [][2]T, p [2]T) (bool, error) {
	in := false
	for i, a := range ring {
		b := ring[(i+1)%len(ring)]
		if (a[1] > p[1]) != (b[1] > p[1]) {
			x, e := cross2(a, b, p)
			if e != nil {
				return false, e
			}
			if (x > 0) == (b[1] > a[1]) {
				in = !in
			}
		}
	}
	return in, nil
}
