package archgeom

// StairDesign combines the layout, caller-limit checks and headroom opening.
// OpeningStart is zero and HasOpeningStart is false when there is no tread.
type StairDesign[T Float] struct {
	Layout          StairLayout[T]
	Check           StairCheck
	AllOk           bool
	OpeningStart    T
	HasOpeningStart bool
}

// NewStairDesign validates layout, limits, then positive openingHeight and
// minClear, in that order. Lengths share caller units; angles are radians.
// InvalidInputError names a bad input; NotFiniteError reports overflow.
func NewStairDesign[T Float](totalRise, maxRiser, tread T, limits *StairLimits[T], openingHeight, minClear T) (StairDesign[T], error) {
	layout, e := NewStairLayout(totalRise, maxRiser, tread)
	if e != nil {
		return StairDesign[T]{}, e
	}
	check, e := NewStairCheck(layout.Riser, tread, limits)
	if e != nil {
		return StairDesign[T]{}, e
	}
	if e = positiveInputs([]string{"opening_height", "min_clear"}, openingHeight, minClear); e != nil {
		return StairDesign[T]{}, e
	}
	if minClear > openingHeight {
		return StairDesign[T]{}, invalidInput("min_clear", "must not exceed opening_height")
	}
	v := StairDesign[T]{Layout: layout, Check: check, AllOk: check.AllOk(), HasOpeningStart: layout.Treads != 0}
	if v.HasOpeningStart {
		v.OpeningStart, e = HeadroomOpeningStart(totalRise, layout.TotalRun, openingHeight, minClear)
	}
	return v, e
}

// RoofKind selects two gable planes or four hip planes over a rectangle.
type RoofKind uint8

const (
	// RoofGable has its ridge parallel to the length.
	RoofGable RoofKind = iota
	// RoofHip requires length at least width.
	RoofHip
)

// RoofAreas holds plan and surface areas, edge lengths, rise and rafter length.
// Areas use squared caller units; every other field uses caller length units.
type RoofAreas[T Float] struct {
	PlanArea, RoofArea, EaveLength, RidgeLength, RakeLength, HipLength, GableWallArea, Rise, RafterLength T
}

// NewRoofAreas includes overhang on all sides. Positive length, width and pitch
// precede nonnegative overhang in validation; a hip needs length >= width.
// InvalidInputError names bad input; NotFiniteError reports result overflow.
func NewRoofAreas[T Float](kind RoofKind, length, width, pitch, overhang T) (RoofAreas[T], error) {
	if kind != RoofGable && kind != RoofHip {
		return RoofAreas[T]{}, invalidInput("kind", "must be gable or hip")
	}
	if e := positiveInputs([]string{"length", "width", "pitch"}, length, width, pitch); e != nil {
		return RoofAreas[T]{}, e
	}
	if e := checkNonnegative("overhang", overhang); e != nil {
		return RoofAreas[T]{}, e
	}
	if kind == RoofHip && length < width {
		return RoofAreas[T]{}, invalidInput("length", "must not be less than width for a hip roof")
	}
	l, w := length+T(2*overhang), width+T(2*overhang)
	f, e := SlopeFactor(pitch)
	if e != nil {
		return RoofAreas[T]{}, e
	}
	plan, e := finite(l * w)
	if e != nil {
		return RoofAreas[T]{}, e
	}
	area, e := RoofSurfaceArea(plan, pitch)
	if e != nil {
		return RoofAreas[T]{}, e
	}
	half := w * T(.5)
	v := RoofAreas[T]{PlanArea: plan, RoofArea: area, Rise: half * pitch, RafterLength: half * f}
	if kind == RoofGable {
		wall, err := GableEndArea(width, pitch)
		if err != nil {
			return RoofAreas[T]{}, err
		}
		v.EaveLength, v.RidgeLength, v.RakeLength, v.GableWallArea = 2*l, l, T(4*half)*f, 2*wall
	} else {
		v.EaveLength, v.RidgeLength, v.HipLength = 2*(l+w), l-w, T(4*half)*sqrt(T(2)+T(pitch*pitch))
	}
	return v, finiteFields(v.PlanArea, v.RoofArea, v.EaveLength, v.RidgeLength, v.RakeLength, v.HipLength, v.GableWallArea, v.Rise, v.RafterLength)
}
