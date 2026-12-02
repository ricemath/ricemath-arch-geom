package archgeom

// RampLayout splits rise into Runs=ceil(totalRise/maxRunRise), each with RunRise=totalRise/Runs,
// RunLength=RunRise/maxSlope, SlopeLength=hypot(RunLength,RunRise), TotalLength including landings,
// and Angle=atan(maxSlope). Lengths share caller units, Angle is radians; NewRampLayout reports errors.
type RampLayout[T Float] struct {
	Runs                                                uint32
	RunRise, RunLength, SlopeLength, TotalLength, Angle T
}

// RampCheck holds dimensionless flags rise/run<=maxSlope and rise<=maxRunRise; NewRampCheck reports errors.
type RampCheck struct{ SlopeOk, RiseOk bool }

// AllOk returns SlopeOk && RiseOk, with no units and no errors.
func (r RampCheck) AllOk() bool { return r.SlopeOk && r.RiseOk }

// CurvedRampSlopes holds dimensionless rise/(turn*radius) at three radii and CentreLength=hypot(centreRadius*turn,rise).
// CentreLength uses caller length units; NewCurvedRampSlopes reports errors.
type CurvedRampSlopes[T Float] struct{ Inner, Centre, Outer, CentreLength T }

func positiveInputs[T Float](names []string, values ...T) error {
	for i, v := range values {
		if e := checkPositive(names[i], v); e != nil {
			return e
		}
	}
	return nil
}

// NewCurvedRampSlopes computes (rise/turn)/(centreRadius +/- width/2) and hypot(centreRadius*turn,rise).
// Lengths share units, turn is radians, slopes dimensionless. InvalidInputError checks positive finite
// rise, turn, centre_radius, width in order, then width<2*centreRadius; NotFiniteError reports overflow.
func NewCurvedRampSlopes[T Float](rise T, turn T, centreRadius T, width T) (CurvedRampSlopes[T], error) {
	if e := positiveInputs([]string{"rise", "turn", "centre_radius", "width"}, rise, turn, centreRadius, width); e != nil {
		return CurvedRampSlopes[T]{}, e
	}
	if width >= 2*centreRadius {
		return CurvedRampSlopes[T]{}, &InvalidInputError{Name: "width", Reason: "must be less than twice centre_radius"}
	}
	inner, outer, q := centreRadius-T(width*.5), centreRadius+T(width*.5), rise/turn
	r := CurvedRampSlopes[T]{q / inner, q / centreRadius, q / outer, hypot(T(centreRadius*turn), rise)}
	return r, finiteFields(r.Inner, r.Centre, r.Outer, r.CentreLength)
}

// ResultantSlope returns hypot(running,cross), a dimensionless slope.
// InvalidInputError checks finite running then cross; NotFiniteError reports overflow.
func ResultantSlope[T Float](running T, cross T) (T, error) {
	if e := checkFinite("running", running); e != nil {
		return 0, e
	}
	if e := checkFinite("cross", cross); e != nil {
		return 0, e
	}
	return finite(hypot(running, cross))
}

// NewRampLayout uses n=max(ceil(totalRise/maxRunRise),1), runRise=totalRise/n, runLength=runRise/maxSlope,
// slopeLength=hypot(runLength,runRise), totalLength=n*runLength+(n-1)*landing, angle=atan(maxSlope).
// Lengths share units, angle is radians. InvalidInputError checks positive finite total_rise, max_slope,
// max_run_rise then nonnegative finite landing, and count<=2^24; NotFiniteError reports overflow.
func NewRampLayout[T Float](totalRise T, maxSlope T, maxRunRise T, landing T) (RampLayout[T], error) {
	if e := positiveInputs([]string{"total_rise", "max_slope", "max_run_rise"}, totalRise, maxSlope, maxRunRise); e != nil {
		return RampLayout[T]{}, e
	}
	if e := checkNonnegative("landing", landing); e != nil {
		return RampLayout[T]{}, e
	}
	n := fmax(ceil(totalRise/maxRunRise), T(1))
	runs, ok := toCount(n)
	if !ok {
		return RampLayout[T]{}, &InvalidInputError{Name: "max_run_rise", Reason: "gives more than 16 777 216 runs"}
	}
	rr := totalRise / n
	rl := rr / maxSlope
	r := RampLayout[T]{runs, rr, rl, hypot(rl, rr), T(n*rl) + T(T(n-1)*landing), atan(maxSlope)}
	return r, finiteFields(r.RunRise, r.RunLength, r.SlopeLength, r.TotalLength, r.Angle)
}

// NewRampCheck compares rise/run<=maxSlope and rise<=maxRunRise, including equality.
// Lengths share units, slopes and flags are dimensionless. InvalidInputError checks positive finite
// rise, run, max_slope, max_run_rise in order. No result-overflow error is needed for comparisons.
func NewRampCheck[T Float](rise T, run T, maxSlope T, maxRunRise T) (RampCheck, error) {
	if e := positiveInputs([]string{"rise", "run", "max_slope", "max_run_rise"}, rise, run, maxSlope, maxRunRise); e != nil {
		return RampCheck{}, e
	}
	return RampCheck{rise/run <= maxSlope, rise <= maxRunRise}, nil
}
