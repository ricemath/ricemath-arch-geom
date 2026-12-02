package archgeom

import "math"

// PrismoidalVolume returns (a1+4*am+a2)*(length/6) in cubic length units.
// Areas use squared units. InvalidInputError checks nonnegative finite a1, am,
// a2, then positive finite length; NotFiniteError reports nonfinite arithmetic.
func PrismoidalVolume[T Float](a1 T, am T, a2 T, length T) (T, error) {
	if e := checkNonnegative("a1", a1); e != nil {
		return 0, e
	}
	if e := checkNonnegative("am", am); e != nil {
		return 0, e
	}
	if e := checkNonnegative("a2", a2); e != nil {
		return 0, e
	}
	if e := checkPositive("length", length); e != nil {
		return 0, e
	}
	return finite((a1 + T(4*am) + a2) * (length / 6))
}

// AverageEndAreaVolume returns (a1+a2)*0.5*length in cubic length units.
// Areas use squared units. InvalidInputError checks nonnegative finite a1, a2,
// then positive finite length; NotFiniteError reports nonfinite arithmetic.
func AverageEndAreaVolume[T Float](a1 T, a2 T, length T) (T, error) {
	if e := checkNonnegative("a1", a1); e != nil {
		return 0, e
	}
	if e := checkNonnegative("a2", a2); e != nil {
		return 0, e
	}
	if e := checkPositive("length", length); e != nil {
		return 0, e
	}
	return finite(T((a1+a2)*.5) * length)
}

// FrustumVolume returns (a1+a2+sqrt(a1)*sqrt(a2))*(height/3) in cubic length units.
// Similar parallel end areas use squared units. InvalidInputError checks
// nonnegative finite a1, a2, then positive finite height; NotFiniteError reports overflow.
func FrustumVolume[T Float](a1 T, a2 T, height T) (T, error) {
	if e := checkNonnegative("a1", a1); e != nil {
		return 0, e
	}
	if e := checkNonnegative("a2", a2); e != nil {
		return 0, e
	}
	if e := checkPositive("height", height); e != nil {
		return 0, e
	}
	return finite((a1 + a2 + T(sqrt(a1)*sqrt(a2))) * (height / 3))
}

// ConeFrustumVolume returns (r1*r1+r1*r2+r2*r2)*(height/3)*pi in cubic length units.
// Radii and height share length units. InvalidInputError checks nonnegative finite
// r1, r2, then positive finite height; NotFiniteError reports nonfinite arithmetic.
func ConeFrustumVolume[T Float](r1 T, r2 T, height T) (T, error) {
	if e := checkNonnegative("r1", r1); e != nil {
		return 0, e
	}
	if e := checkNonnegative("r2", r2); e != nil {
		return 0, e
	}
	if e := checkPositive("height", height); e != nil {
		return 0, e
	}
	return finite(T((T(r1*r1)+T(r1*r2)+T(r2*r2))*(height/3)) * T(math.Pi))
}

// SphericalCapVolume returns pi*(height*height)*(radius-height/3) in cubic length units.
// Radius and height share length units. InvalidInputError checks positive finite
// radius, then finite height in [0,2*radius]; NotFiniteError reports nonfinite arithmetic.
func SphericalCapVolume[T Float](radius T, height T) (T, error) {
	if e := checkPositive("radius", radius); e != nil {
		return 0, e
	}
	if e := checkFinite("height", height); e != nil {
		return 0, e
	}
	if height < 0 || height > T(2)*radius {
		return 0, &InvalidInputError{Name: "height", Reason: "must be in [0, 2 radius]"}
	}
	return finite(T(T(math.Pi)*T(height*height)) * (radius - height/3))
}

// GridVolume returns dx*dy/4 times the weighted sum of (height-datum), in cubic
// length units; corner, edge and interior weights are 1, 2 and 4. Heights are row-major.
// All lengths share units; volume below datum is negative. InvalidInputError checks
// finite heights, columns >= 2, at least two complete rows, positive finite dx, dy,
// then finite datum. NotFiniteError reports nonfinite arithmetic.
func GridVolume[T Float](heights []T, columns int, dx T, dy T, datum T) (T, error) {
	for _, h := range heights {
		if !isFinite(h) {
			return 0, &InvalidInputError{Name: "heights", Reason: "must be finite"}
		}
	}
	if columns < 2 {
		return 0, &InvalidInputError{Name: "columns", Reason: "must be at least 2"}
	}
	if len(heights)%columns != 0 || len(heights)/columns < 2 {
		return 0, &InvalidInputError{Name: "heights", Reason: "must be at least 2 rows of `columns` values"}
	}
	if e := checkPositive("dx", dx); e != nil {
		return 0, e
	}
	if e := checkPositive("dy", dy); e != nil {
		return 0, e
	}
	if e := checkFinite("datum", datum); e != nil {
		return 0, e
	}
	lastRow := len(heights)/columns - 1
	var total T
	for i := 0; i <= lastRow; i++ {
		var sum T
		for j, h := range heights[i*columns : (i+1)*columns] {
			w := T(2)
			if j == 0 || j+1 == columns {
				w = 1
			}
			sum += T(w * (h - datum))
		}
		w := T(2)
		if i == 0 || i == lastRow {
			w = 1
		}
		total += T(w * sum)
	}
	return finite(total * T(T(dx*dy)*.25))
}

// TruncatedPrismVolume returns abs(triangle cross product)*0.5*(h1+h2+h3)/3
// in cubic length units. Coordinates and signed heights share length units.
// InvalidInputError checks finite vertices, finite heights, then nonzero plan
// area (NaN area is also invalid). NotFiniteError reports nonfinite volume.
func TruncatedPrismVolume[T Float](vertices [3][2]T, heights [3]T) (T, error) {
	for _, v := range vertices {
		if !isFinite(v[0]) || !isFinite(v[1]) {
			return 0, &InvalidInputError{Name: "vertices", Reason: "must be finite"}
		}
	}
	for _, h := range heights {
		if !isFinite(h) {
			return 0, &InvalidInputError{Name: "heights", Reason: "must be finite"}
		}
	}
	x1, y1 := vertices[0][0], vertices[0][1]
	x2, y2 := vertices[1][0], vertices[1][1]
	x3, y3 := vertices[2][0], vertices[2][1]
	area := abs(T((x2-x1)*(y3-y1))-T((x3-x1)*(y2-y1))) * .5
	if isNaN(area) || area <= 0 {
		return 0, &InvalidInputError{Name: "vertices", Reason: "must not have zero area"}
	}
	return finite(T(area*(heights[0]+heights[1]+heights[2])) / 3)
}
