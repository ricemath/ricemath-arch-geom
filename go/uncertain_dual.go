package archgeom

import (
	"errors"
	"math"
)

// dual is a value and its partial derivatives for smooth expressions; the
// branch decisions are made by each caller.
type dual struct {
	v float64
	g []float64
}

func dualC(n int, v float64) dual { return dual{v: v, g: make([]float64, n)} }

func dualInputs(values ...float64) []dual {
	out := make([]dual, len(values))
	for i, v := range values {
		out[i] = dual{v: v, g: make([]float64, len(values))}
		out[i].g[i] = 1
	}
	return out
}

func (a dual) plus(b dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] + b.g[i]
	}
	return dual{a.v + b.v, g}
}

func (a dual) neg() dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = -a.g[i]
	}
	return dual{-a.v, g}
}

func (a dual) minus(b dual) dual { return a.plus(b.neg()) }

func (a dual) times(b dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i]*b.v + a.v*b.g[i]
	}
	return dual{a.v * b.v, g}
}

func (a dual) over(b dual) dual {
	v := a.v / b.v
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = (a.g[i] - v*b.g[i]) / b.v
	}
	return dual{v, g}
}

func (a dual) sin() dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] * math.Cos(a.v)
	}
	return dual{math.Sin(a.v), g}
}

func (a dual) cos() dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = -a.g[i] * math.Sin(a.v)
	}
	return dual{math.Cos(a.v), g}
}

func (a dual) hypot(b dual) dual {
	v := math.Hypot(a.v, b.v)
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i]*(a.v/v) + b.g[i]*(b.v/v)
	}
	return dual{v, g}
}

func (a dual) atan2(b dual) dual {
	scale := math.Max(math.Abs(a.v), math.Abs(b.v))
	x, y := b.v/scale, a.v/scale
	norm := x*x + y*y
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = (a.g[i]*x - b.g[i]*y) / norm / scale
	}
	return dual{math.Atan2(a.v, b.v), g}
}

func (a dual) atan() dual { return a.atan2(dualC(len(a.g), 1)) }

// fieldCalc runs one output of a multi-output call. A hard error stops the call;
// an unavailable output keeps NaN and Err while the other outputs stay normal.
func fieldCalc[T Float](c calc[T]) (Uncertain[T], error) {
	u, err := c.run()
	if err == nil {
		return u, nil
	}
	var ue *UnavailableError
	if errors.As(err, &ue) {
		if u.Err == nil {
			u = unavailable(c.nominal, ue.Reason)
		}
		return u, nil
	}
	return Uncertain[T]{}, err
}

// allUnavailable returns the error of a call whose outputs are all unavailable.
func allUnavailable[T Float](us ...Uncertain[T]) error {
	for _, u := range us {
		if u.Err == nil {
			return nil
		}
	}
	return &UnavailableError{Reason: "no output has a representable uncertainty"}
}
