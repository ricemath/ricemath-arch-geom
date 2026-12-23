package archgeom

import "math"

// WinderTread holds three tread widths in caller length units and area in squared units.
type WinderTread[T Float] struct{ NarrowWidth, WalklineWidth, WideWidth, Area T }

// NewWinderTread computes a wedge tread at the narrow end, walking line and wide end.
// Angle is in (0, pi) radians, innerDistance is nonnegative, stairWidth is positive,
// and walklineDistance is in [0, stairWidth]. InvalidInputError names the first bad
// argument; NotFiniteError reports overflow. Width at distance d is 2*d*tan(angle/2).
func NewWinderTread[T Float](angle, innerDistance, stairWidth, walklineDistance T) (WinderTread[T], error) {
	if e := checkPositive("angle", angle); e != nil {
		return WinderTread[T]{}, e
	}
	if angle >= T(math.Pi) {
		return WinderTread[T]{}, invalidInput("angle", "must be less than PI")
	}
	if e := checkNonnegative("inner_distance", innerDistance); e != nil {
		return WinderTread[T]{}, e
	}
	if e := checkPositive("stair_width", stairWidth); e != nil {
		return WinderTread[T]{}, e
	}
	if e := checkNonnegative("walkline_distance", walklineDistance); e != nil {
		return WinderTread[T]{}, e
	}
	if walklineDistance > stairWidth {
		return WinderTread[T]{}, invalidInput("walkline_distance", "must not exceed stair_width")
	}
	t := tan(angle * T(.5))
	v := WinderTread[T]{2 * innerDistance * t, 2 * (innerDistance + walklineDistance) * t, 2 * (innerDistance + stairWidth) * t, t * stairWidth * (T(2*innerDistance) + stairWidth)}
	return v, finiteFields(v.NarrowWidth, v.WalklineWidth, v.WideWidth, v.Area)
}

// FlightClearance holds vertical and normal clear heights in caller length units.
// A negative value means the opening is below the nosing line.
type FlightClearance[T Float] struct{ Vertical, Normal T }

// FlightClearHeight returns openingHeight-totalRise*openingStart/totalRun and
// its component normal to the nosing line. Lengths use one unit. Rise, run and
// opening height must be positive and finite; openingStart is in [0,totalRun].
// InvalidInputError names the first bad argument; NotFiniteError reports overflow.
func FlightClearHeight[T Float](totalRise, totalRun, openingStart, openingHeight T) (FlightClearance[T], error) {
	if e := positiveInputs([]string{"total_rise", "total_run"}, totalRise, totalRun); e != nil {
		return FlightClearance[T]{}, e
	}
	if e := checkNonnegative("opening_start", openingStart); e != nil {
		return FlightClearance[T]{}, e
	}
	if openingStart > totalRun {
		return FlightClearance[T]{}, invalidInput("opening_start", "must not exceed total_run")
	}
	if e := checkPositive("opening_height", openingHeight); e != nil {
		return FlightClearance[T]{}, e
	}
	vertical := openingHeight - totalRise*openingStart/totalRun
	v := FlightClearance[T]{vertical, vertical * totalRun / hypot(totalRise, totalRun)}
	return v, finiteFields(v.Vertical, v.Normal)
}

// WinderClearHeight returns openingHeight-winderRise*openingAngle/turn.
// Turn is positive radians; openingAngle is in [0,turn]. Rise and openingHeight
// are positive lengths in one unit. InvalidInputError names the first bad
// argument; NotFiniteError reports overflow. Clear height can be negative.
func WinderClearHeight[T Float](turn, winderRise, openingAngle, openingHeight T) (T, error) {
	if e := positiveInputs([]string{"turn", "winder_rise"}, turn, winderRise); e != nil {
		return 0, e
	}
	if e := checkNonnegative("opening_angle", openingAngle); e != nil {
		return 0, e
	}
	if openingAngle > turn {
		return 0, invalidInput("opening_angle", "must not exceed turn")
	}
	if e := checkPositive("opening_height", openingHeight); e != nil {
		return 0, e
	}
	return finite(openingHeight - winderRise*openingAngle/turn)
}

// HeadroomOpeningStart returns (openingHeight-minClear)*totalRun/totalRise,
// in caller length units. All inputs must be positive and finite, with minClear
// no greater than openingHeight. InvalidInputError names the first bad argument;
// NotFiniteError reports overflow. The result can exceed the flight run.
func HeadroomOpeningStart[T Float](totalRise, totalRun, openingHeight, minClear T) (T, error) {
	if e := positiveInputs([]string{"total_rise", "total_run", "opening_height", "min_clear"}, totalRise, totalRun, openingHeight, minClear); e != nil {
		return 0, e
	}
	if minClear > openingHeight {
		return 0, invalidInput("min_clear", "must not exceed opening_height")
	}
	return finite((openingHeight - minClear) * totalRun / totalRise)
}

// LandingLayout holds stair counts and lengths in caller units. Longer flights
// come first; LandingHeight is the first landing height above the lower floor.
type LandingLayout[T Float] struct {
	Risers, Flights, Landings, RisersLongest, RisersShortest uint32
	Riser, LandingHeight, TotalRun                           T
}

// StairLandings divides a rise into equal risers and flights with level landings.
// All lengths are positive and finite, except landingDepth may be zero. Counts
// are limited to 2^24 and flights cannot exceed risers. InvalidInputError names
// the first invalid input; NotFiniteError reports result overflow.
func StairLandings[T Float](totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth T) (LandingLayout[T], error) {
	if e := positiveInputs([]string{"total_rise", "max_riser", "max_flight_rise", "tread_depth"}, totalRise, maxRiser, maxFlightRise, treadDepth); e != nil {
		return LandingLayout[T]{}, e
	}
	if e := checkNonnegative("landing_depth", landingDepth); e != nil {
		return LandingLayout[T]{}, e
	}
	n, g := fmax(ceil(totalRise/maxRiser), T(1)), fmax(ceil(totalRise/maxFlightRise), T(1))
	risers, ok := toCount(n)
	if !ok {
		return LandingLayout[T]{}, invalidInput("max_riser", "gives more than 16 777 216 risers")
	}
	flights, ok := toCount(g)
	if !ok {
		return LandingLayout[T]{}, invalidInput("max_flight_rise", "gives more than 16 777 216 flights")
	}
	if flights > risers {
		return LandingLayout[T]{}, invalidInput("max_flight_rise", "gives a flight with no riser")
	}
	shortest, longest := risers/flights, (risers+flights-1)/flights
	riser := totalRise / n
	v := LandingLayout[T]{risers, flights, flights - 1, longest, shortest, riser, T(longest) * riser, T((n-g)*treadDepth) + (g-1)*landingDepth}
	return v, finiteFields(v.Riser, v.LandingHeight, v.TotalRun)
}
