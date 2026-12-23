package archgeom

import "math"

// ArcSegmentUncertainty holds one uncertain output for each field of ArcSegment.
// An unavailable field has NaN and Err; the others stay normal.
type ArcSegmentUncertainty[T Float] struct{ Radius, Angle, Chord, Rise, ArcLength, Area Uncertain[T] }

func arcFields[T Float](nom ArcSegment[T], names []string, m []Measured[T], corr [][]T, b [][2]float64, radius, angle, chord, rise dual) (ArcSegmentUncertainty[T], error) {
	mk := func(nv T, d dual) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nv, names, m, corr, b, d.g, "", noSlope, true, nil})
	}
	area := radius.times(radius).times(angle.minus(angle.sin())).over(dualC(2, 2))
	var r ArcSegmentUncertainty[T]
	var err error
	for _, s := range []struct {
		dst *Uncertain[T]
		nv  T
		d   dual
	}{
		{&r.Radius, nom.Radius, radius},
		{&r.Angle, nom.Angle, angle},
		{&r.Chord, nom.Chord, chord},
		{&r.Rise, nom.Rise, rise},
		{&r.ArcLength, nom.ArcLength, radius.times(angle)},
		{&r.Area, nom.Area, area},
	} {
		if *s.dst, err = mk(s.nv, s.d); err != nil {
			return ArcSegmentUncertainty[T]{}, err
		}
	}
	if e := allUnavailable(r.Radius, r.Angle, r.Chord, r.Rise, r.ArcLength, r.Area); e != nil {
		return r, e
	}
	return r, nil
}

func arcFromRadiusAngleCalc[T Float](m []Measured[T], corr [][]T) (ArcSegmentUncertainty[T], error) {
	nominal, err := ArcFromRadiusAngle(m[0].Value, m[1].Value)
	if err != nil {
		return ArcSegmentUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value))
	radius, angle := d[0], d[1]
	two := dualC(2, 2)
	chord := two.times(radius).times(angle.over(two).sin())
	q := angle.over(dualC(2, 4)).sin()
	rise := two.times(radius).times(q).times(q)
	return arcFields(nominal, []string{"radius", "angle"}, m, corr, [][2]float64{nonneg, {0, 2 * math.Pi}}, radius, angle, chord, rise)
}

// ArcFromRadiusAngleU is ArcFromRadiusAngle with measured inputs.
func ArcFromRadiusAngleU[T Float](radius, angle Measured[T]) (ArcSegmentUncertainty[T], error) {
	return arcFromRadiusAngleCalc([]Measured[T]{radius, angle}, nil)
}

// ArcFromRadiusAnglePropagate is ArcFromRadiusAngle with a correlation matrix.
func ArcFromRadiusAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (ArcSegmentUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return ArcSegmentUncertainty[T]{}, err
	}
	return arcFromRadiusAngleCalc(m, correlation)
}

func arcFromChordRiseCalc[T Float](m []Measured[T], corr [][]T) (ArcSegmentUncertainty[T], error) {
	nominal, err := ArcFromChordRise(m[0].Value, m[1].Value)
	if err != nil {
		return ArcSegmentUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value))
	chord, rise := d[0], d[1]
	radius := chord.times(chord).over(dualC(2, 4).times(rise)).plus(rise).over(dualC(2, 2))
	angle := dualC(2, 4).times(dualC(2, 2).times(rise).over(chord).atan())
	return arcFields(nominal, []string{"chord", "rise"}, m, corr, [][2]float64{nonneg, nonneg}, radius, angle, chord, rise)
}

// ArcFromChordRiseU is ArcFromChordRise with measured inputs.
func ArcFromChordRiseU[T Float](chord, rise Measured[T]) (ArcSegmentUncertainty[T], error) {
	return arcFromChordRiseCalc([]Measured[T]{chord, rise}, nil)
}

// ArcFromChordRisePropagate is ArcFromChordRise with a correlation matrix.
func ArcFromChordRisePropagate[T Float](values, stdDev []T, correlation [][]T) (ArcSegmentUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return ArcSegmentUncertainty[T]{}, err
	}
	return arcFromChordRiseCalc(m, correlation)
}

// RafterCutsUncertainty holds one uncertain output for each field of RafterCuts.
type RafterCutsUncertainty[T Float] struct{ BackingA, BackingB, SideCutA, SideCutB Uncertain[T] }

func rafterCutsCalc[T Float](m []Measured[T], corr [][]T) (RafterCutsUncertainty[T], error) {
	nom, err := NewRafterCuts(m[0].Value, m[1].Value)
	if err != nil {
		return RafterCutsUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value))
	pa, pb := d[0], d[1]
	one := dualC(2, 1)
	norm := pa.hypot(pb).hypot(pa.times(pb))
	names, b := []string{"pitch_a", "pitch_b"}, [][2]float64{nonneg, nonneg}
	mk := func(nv T, x dual) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nv, names, m, corr, b, x.g, "", noSlope, true, nil})
	}
	var r RafterCutsUncertainty[T]
	if r.BackingA, err = mk(nom.BackingA, pa.times(pa).over(pb.times(norm)).atan()); err != nil {
		return RafterCutsUncertainty[T]{}, err
	}
	if r.BackingB, err = mk(nom.BackingB, pb.times(pb).over(pa.times(norm)).atan()); err != nil {
		return RafterCutsUncertainty[T]{}, err
	}
	if r.SideCutA, err = mk(nom.SideCutA, pb.times(one.hypot(pa)).atan2(pa)); err != nil {
		return RafterCutsUncertainty[T]{}, err
	}
	if r.SideCutB, err = mk(nom.SideCutB, pa.times(one.hypot(pb)).atan2(pb)); err != nil {
		return RafterCutsUncertainty[T]{}, err
	}
	if e := allUnavailable(r.BackingA, r.BackingB, r.SideCutA, r.SideCutB); e != nil {
		return r, e
	}
	return r, nil
}

// RafterCutsU is NewRafterCuts with measured inputs.
func RafterCutsU[T Float](pitchA, pitchB Measured[T]) (RafterCutsUncertainty[T], error) {
	return rafterCutsCalc([]Measured[T]{pitchA, pitchB}, nil)
}

// RafterCutsPropagate is NewRafterCuts with a correlation matrix.
func RafterCutsPropagate[T Float](values, stdDev []T, correlation [][]T) (RafterCutsUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return RafterCutsUncertainty[T]{}, err
	}
	return rafterCutsCalc(m, correlation)
}
