package archgeom

// PolygonProps holds shoelace area, signed area, boundary length, and centroid.
// Areas use squared length units; Perimeter, Cx, Cy use length units. Constructors report errors.
type (
	PolygonProps[T Float] struct{ Area, SignedArea, Perimeter, Cx, Cy T }
	polygonSums[T Float]  struct {
		cross, mx, my, perimeter T
		origin                   [2]T
	}
)

func finiteFields[T Float](values ...T) error {
	for _, v := range values {
		if !isFinite(v) {
			return &NotFiniteError{}
		}
	}
	return nil
}

func shoelace[T Float](v [][2]T, name string) (polygonSums[T], error) {
	var s polygonSums[T]
	if len(v) < 3 {
		return s, &InvalidInputError{Name: name, Reason: "needs at least 3 vertices"}
	}
	for _, p := range v {
		for _, x := range p {
			if e := checkFinite(name, x); e != nil {
				return s, e
			}
		}
	}
	s.origin = v[0]
	ox, oy := s.origin[0], s.origin[1]
	for i, p := range v {
		q := v[(i+1)%len(v)]
		ax, ay, bx, by := p[0]-ox, p[1]-oy, q[0]-ox, q[1]-oy
		c := T(ax*by) - T(bx*ay)
		s.cross += c
		s.mx += T((ax + bx) * c)
		s.my += T((ay + by) * c)
		s.perimeter += hypot(q[0]-p[0], q[1]-p[1])
	}
	if s.cross == 0 {
		return s, &InvalidInputError{Name: name, Reason: "has zero area"}
	}
	return s, nil
}

// NewPolygonProps uses local shoelace sums: signed area=s2/2, centroid=o+(sx,sy)/(3*s2).
// Areas use squared length units; perimeter and centroid use length units. InvalidInputError
// names vertices for fewer than three, nonfinite, or zero-area vertices; NotFiniteError reports overflow.
// Either orientation and repeated closure are accepted; self-crossings are not checked.
func NewPolygonProps[T Float](vertices [][2]T) (PolygonProps[T], error) {
	s, e := shoelace(vertices, "vertices")
	if e != nil {
		return PolygonProps[T]{}, e
	}
	signed := s.cross * T(.5)
	d := 3 * s.cross
	p := PolygonProps[T]{abs(signed), signed, s.perimeter, s.origin[0] + s.mx/d, s.origin[1] + s.my/d}
	return p, finiteFields(p.Area, p.SignedArea, p.Perimeter, p.Cx, p.Cy)
}

// PolygonVolumeUnderPlane returns area*z(centroid), z=z0+gx*x+gy*y, in cubic length units.
// z0 is a length; gx and gy are dimensionless. InvalidInputError checks vertices as in
// NewPolygonProps, then finite z0, gx, gy in order. NotFiniteError reports result overflow.
func PolygonVolumeUnderPlane[T Float](vertices [][2]T, z0 T, gx T, gy T) (T, error) {
	s, e := shoelace(vertices, "vertices")
	if e != nil {
		return 0, e
	}
	for _, a := range []struct {
		name string
		v    T
	}{{"z0", z0}, {"gx", gx}, {"gy", gy}} {
		if e := checkFinite(a.name, a.v); e != nil {
			return 0, e
		}
	}
	d := 3 * s.cross
	z := T(T(z0+T(gx*s.origin[0]))+T(gy*s.origin[1])) + T(T(gx*(s.mx/d))+T(gy*(s.my/d)))
	return finite(abs(s.cross*T(.5)) * z)
}

func ringMoments[T Float](s polygonSums[T], o [2]T) (area, mx, my T, e error) {
	area = abs(s.cross * T(.5))
	d := 3 * s.cross
	dx := T(s.origin[0]-o[0]) + s.mx/d
	dy := T(s.origin[1]-o[1]) + s.my/d
	mx = area * dx
	my = area * dy
	e = finiteFields(area, d, s.mx, s.my, dx, dy, mx, my, s.perimeter)
	return
}

// PolygonWithHolesProps subtracts absolute hole areas and moments from the outer ring;
// centroid=o+netMoment/netArea, signed area follows outer orientation, perimeter sums all rings.
// Areas use squared length units; other fields use length units. InvalidInputError names outer
// or holes for bad rings, or holes for nonpositive net area; NotFiniteError reports overflow.
// Rings may have either orientation. Containment and intersections are not checked.
func PolygonWithHolesProps[T Float](outer [][2]T, holes [][][2]T) (PolygonProps[T], error) {
	s, e := shoelace(outer, "outer")
	if e != nil {
		return PolygonProps[T]{}, e
	}
	area, mx, my, e := ringMoments(s, s.origin)
	if e != nil {
		return PolygonProps[T]{}, e
	}
	perimeter := s.perimeter
	for _, hole := range holes {
		r, e := shoelace(hole, "holes")
		if e != nil {
			return PolygonProps[T]{}, e
		}
		a, x, y, e := ringMoments(r, s.origin)
		if e != nil {
			return PolygonProps[T]{}, e
		}
		area -= a
		mx -= x
		my -= y
		perimeter += r.perimeter
		if e := finiteFields(area, mx, my, perimeter); e != nil {
			return PolygonProps[T]{}, e
		}
	}
	if area <= 0 {
		return PolygonProps[T]{}, &InvalidInputError{Name: "holes", Reason: "net area must be greater than 0"}
	}
	signed := area
	if s.cross < 0 {
		signed = -area
	}
	p := PolygonProps[T]{area, signed, perimeter, s.origin[0] + mx/area, s.origin[1] + my/area}
	return p, finiteFields(p.Cx, p.Cy)
}
