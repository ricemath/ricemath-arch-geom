package archgeom

import (
	"errors"
	"math"
	"testing"
)

// Scenario: Rust unavailable output parity.
func TestUncertainRampAndSlopes(t *testing.T) {
	r, err := ResultantSlopeU(Exact(0.0), Exact(0.0))
	if err != nil || r.Value != 0 || r.StdDev != 0 {
		t.Errorf("exact origin: %v %v", r, err)
	}
	var un *UnavailableError
	_, err = ResultantSlopeU(Measured[float64]{Value: 0.001, StdDev: 0.01}, Exact(0.0))
	if !errors.As(err, &un) {
		t.Errorf("origin unavailable expected: %v", err)
	}
	plain, err := NewRampLayout(1.5, 0.08, 0.5, 1.2)
	if err != nil {
		t.Fatal(err)
	}
	// A run count that changes within two standard deviations makes only the count-dependent outputs unavailable.
	u, err := RampLayoutU(Measured[float64]{Value: 1.5, StdDev: 0.05}, Exact(0.08), Exact(0.5), Exact(1.2))
	if err != nil || u.Runs != plain.Runs || !errors.Is(u.RunRise.Err, ErrUnavailable) || !math.IsNaN(u.RunRise.StdDev) || u.Angle.Err != nil {
		t.Errorf("ramp layout seam: %+v %v", u, err)
	}
	u, err = RampLayoutU(Measured[float64]{Value: 1.4, StdDev: 0.001}, Exact(0.08), Exact(0.5), Exact(1.2))
	if err != nil || u.RunRise.Err != nil || u.TotalLength.StdDev <= 0 {
		t.Errorf("ramp layout away from seam: %+v %v", u, err)
	}
	c, err := CurvedRampSlopesU(Exact(0.5), Exact(1.5), Measured[float64]{Value: 2, StdDev: 0.01}, Exact(1.0))
	if err != nil || c.Centre.StdDev <= 0 {
		t.Errorf("curved ramp: %+v %v", c, err)
	}
}

func TestUncertainRemainingForms(t *testing.T) {
	a, err := ArcFromRadiusAngleU(Measured[float64]{Value: 2, StdDev: 0.01}, Exact(1.0))
	pa := must(ArcFromRadiusAngle(2.0, 1.0))
	if err != nil || a.Chord.Value != pa.Chord || a.Area.StdDev <= 0 || a.Angle.StdDev != 0 {
		t.Errorf("arc: %+v %v", a, err)
	}
	if _, err = ArcFromChordRiseU(Exact(4.0), Measured[float64]{Value: 1, StdDev: 0.01}); err != nil {
		t.Error(err)
	}
	rc, err := RafterCutsU(Measured[float64]{Value: 0.5, StdDev: 0.01}, Exact(0.75))
	prc := must(NewRafterCuts(0.5, 0.75))
	if err != nil || rc.BackingA.Value != prc.BackingA || rc.SideCutB.StdDev <= 0 {
		t.Errorf("cuts: %+v %v", rc, err)
	}
	w, err := WinderTreadU(Measured[float64]{Value: 0.5, StdDev: 0.01}, Exact(0.1), Exact(1.0), Exact(0.5))
	if err != nil || w.Area.StdDev <= 0 {
		t.Errorf("winder tread: %+v %v", w, err)
	}
	fc, err := FlightClearHeightU(Exact(2.7), Exact(3.6), Exact(1.0), Measured[float64]{Value: 2.0, StdDev: 0.01})
	pf := must(FlightClearHeight(2.7, 3.6, 1.0, 2.0))
	if err != nil || fc.Vertical.Value != pf.Vertical || fc.Normal.StdDev <= 0 {
		t.Errorf("flight clear: %+v %v", fc, err)
	}
	wc, err := WinderClearHeightU(Exact(1.5), Exact(0.6), Exact(0.5), Measured[float64]{Value: 2.0, StdDev: 0.01})
	if err != nil || wc.StdDev <= 0 {
		t.Errorf("winder clear: %+v %v", wc, err)
	}
	hs, err := HeadroomOpeningStartU(Exact(2.7), Exact(3.6), Measured[float64]{Value: 2.0, StdDev: 0.01}, Exact(1.9))
	if err != nil || hs.StdDev <= 0 {
		t.Errorf("headroom start: %+v %v", hs, err)
	}
}
