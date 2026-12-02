package archgeom

import "math"

// StairLayout describes n=max(ceil(totalRise/maxRiser),1) equal risers and n-1 treads.
// Riser=totalRise/n, TotalRun=(n-1)*tread, Angle=atan2(Riser,tread),
// NosingLine=(n-1)*hypot(Riser,tread), StepSum=2*Riser+tread.
// Lengths share caller units; Angle is radians. NewStairLayout reports errors.
type StairLayout[T Float] struct {
	Risers                               uint32
	Riser                                T
	Treads                               uint32
	TotalRun, Angle, NosingLine, StepSum T
}

// StairLimits supplies inclusive min<=value<=max ranges for riser, tread and
// 2*riser+tread, all in caller length units. NewStairCheck validates the ranges.
type StairLimits[T Float] struct {
	RiserMin, RiserMax, TreadMin, TreadMax, StepSumMin, StepSumMax T
}

// StairCheck holds dimensionless min<=value<=max flags for riser, tread and
// 2*riser+tread. NewStairCheck reports input errors; false flags are not errors.
type StairCheck struct{ RiserOk, TreadOk, StepSumOk bool }

// AllOk returns RiserOk && TreadOk && StepSumOk, with no units or errors.
func (s StairCheck) AllOk() bool { return s.RiserOk && s.TreadOk && s.StepSumOk }

// SpiralStairLayout describes n=max(ceil(totalRise/maxRiser),1) risers and n-1 treads.
// Riser=totalRise/n, TreadAngle=turn/(n-1), WalklineTread=radius*TreadAngle,
// WalklineAngle=atan2(Riser,WalklineTread), RisePerTurn=Riser*(2*pi/TreadAngle).
// Lengths share caller units; angles are radians. NewSpiralStairLayout reports errors.
type SpiralStairLayout[T Float] struct {
	Risers                                                uint32
	Riser                                                 T
	Treads                                                uint32
	TreadAngle, WalklineTread, WalklineAngle, RisePerTurn T
}

// NewStairLayout computes n=max(ceil(totalRise/maxRiser),1), riser=totalRise/n,
// run=(n-1)*tread, angle=atan2(riser,tread), nosing=(n-1)*hypot(riser,tread),
// stepSum=2*riser+tread. Lengths share units; angle is radians.
// InvalidInputError checks positive finite total_rise, max_riser, tread in order,
// then names max_riser for counts above 2^24. NotFiniteError reports result overflow.
func NewStairLayout[T Float](totalRise T, maxRiser T, tread T) (StairLayout[T], error) {
	if e := positiveInputs([]string{"total_rise", "max_riser", "tread"}, totalRise, maxRiser, tread); e != nil {
		return StairLayout[T]{}, e
	}
	n := fmax(ceil(totalRise/maxRiser), T(1))
	risers, ok := toCount(n)
	if !ok {
		return StairLayout[T]{}, &InvalidInputError{Name: "max_riser", Reason: "gives more than 16 777 216 risers"}
	}
	riser, t := totalRise/n, n-1
	treads, ok := toCount(t)
	if !ok {
		return StairLayout[T]{}, &InvalidInputError{Name: "max_riser", Reason: "gives more than 16 777 216 risers"}
	}
	s := StairLayout[T]{risers, riser, treads, t * tread, atan2(riser, tread), t * hypot(riser, tread), T(2*riser) + tread}
	return s, finiteFields(s.Riser, s.TotalRun, s.Angle, s.NosingLine, s.StepSum)
}

// NewStairCheck compares riser, tread and 2*riser+tread with inclusive caller
// limits, all in one length unit. Flags are dimensionless; out-of-range values
// return false flags. InvalidInputError checks positive finite riser then tread,
// a nonnil limits pointer, then finite nonnegative limits in field order.
// A maximum below its minimum names that maximum. An overflowing step sum fails
// its comparison without a NotFiniteError, matching the comparison-only formula.
func NewStairCheck[T Float](riser T, tread T, limits *StairLimits[T]) (StairCheck, error) {
	if e := positiveInputs([]string{"riser", "tread"}, riser, tread); e != nil {
		return StairCheck{}, e
	}
	if limits == nil {
		return StairCheck{}, &InvalidInputError{Name: "limits", Reason: "must not be nil"}
	}
	for _, r := range []struct {
		minName string
		min     T
		maxName string
		max     T
	}{
		{"riser_min", limits.RiserMin, "riser_max", limits.RiserMax},
		{"tread_min", limits.TreadMin, "tread_max", limits.TreadMax},
		{"step_sum_min", limits.StepSumMin, "step_sum_max", limits.StepSumMax},
	} {
		if e := checkNonnegative(r.minName, r.min); e != nil {
			return StairCheck{}, e
		}
		if e := checkNonnegative(r.maxName, r.max); e != nil {
			return StairCheck{}, e
		}
		if r.max < r.min {
			return StairCheck{}, &InvalidInputError{Name: r.maxName, Reason: "must not be less than the min"}
		}
	}
	s := T(2*riser) + tread
	return StairCheck{
		limits.RiserMin <= riser && riser <= limits.RiserMax,
		limits.TreadMin <= tread && tread <= limits.TreadMax,
		limits.StepSumMin <= s && s <= limits.StepSumMax,
	}, nil
}

// NewSpiralStairLayout computes n=max(ceil(totalRise/maxRiser),1), riser=totalRise/n,
// t=n-1, treadAngle=turn/t, walklineTread=walklineRadius*treadAngle,
// walklineAngle=atan2(riser,walklineTread), risePerTurn=riser*(2*pi/treadAngle).
// Lengths share caller units; turn and returned angles are radians.
// InvalidInputError checks positive finite total_rise, max_riser, turn,
// walkline_radius in order, then names max_riser for counts above 2^24 or a
// single riser without a tread. NotFiniteError reports nonfinite result fields.
func NewSpiralStairLayout[T Float](totalRise T, maxRiser T, turn T, walklineRadius T) (SpiralStairLayout[T], error) {
	if e := positiveInputs([]string{"total_rise", "max_riser", "turn", "walkline_radius"}, totalRise, maxRiser, turn, walklineRadius); e != nil {
		return SpiralStairLayout[T]{}, e
	}
	n := fmax(ceil(totalRise/maxRiser), T(1))
	risers, ok := toCount(n)
	if !ok {
		return SpiralStairLayout[T]{}, &InvalidInputError{Name: "max_riser", Reason: "gives more than 16 777 216 risers"}
	}
	t := n - 1
	if t < 1 {
		return SpiralStairLayout[T]{}, &InvalidInputError{Name: "max_riser", Reason: "gives one riser with no tread"}
	}
	treads, ok := toCount(t)
	if !ok {
		return SpiralStairLayout[T]{}, &InvalidInputError{Name: "max_riser", Reason: "gives more than 16 777 216 risers"}
	}
	riser, angle := totalRise/n, turn/t
	walk := walklineRadius * angle
	s := SpiralStairLayout[T]{risers, riser, treads, angle, walk, atan2(riser, walk), riser * (T(2*math.Pi) / angle)}
	return s, finiteFields(s.Riser, s.TreadAngle, s.WalklineTread, s.WalklineAngle, s.RisePerTurn)
}
