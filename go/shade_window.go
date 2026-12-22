package archgeom

import "math"

type shadeWindow[T Float] struct{ projection, gap, far, width, height, v, t T }

func (w shadeWindow[T]) integral(x T) (T, error) {
	reach, e := finite(w.projection * w.v)
	if e != nil {
		return 0, e
	}
	if reach <= w.gap {
		return 0, nil
	}
	plateau := clampFraction((reach - w.gap) / w.height)
	if w.t == 0 {
		return plateau * x, nil
	}
	span, e := finite(w.width + w.far)
	if e != nil {
		return 0, e
	}
	bottom, e := finite(w.gap + w.height)
	if e != nil {
		return 0, e
	}
	depth, e := finite(fmin(w.projection, bottom/w.v) * w.t)
	if e != nil {
		return 0, e
	}
	full := fmin(fmax(span-depth, 0), w.width)
	end := fmin(fmax(span-T(w.gap/w.v*w.t), 0), w.width)
	shaded := func(u T) T { return clampFraction((T(fmin(w.projection, (span-u)/w.t)*w.v) - w.gap) / w.height) }
	if x <= full {
		return plateau * x, nil
	}
	head, upper := plateau*full, fmin(x, end)
	return finite(head + T((upper-full)*(T(shaded(full)*.5)+shaded(upper)*.5)))
}

func (w shadeWindow[T]) fraction(fw, offset T) (T, error) {
	start := fmin(fmax(T(w.width+offset)-fw, 0), w.width)
	strip := w.width - start
	integral, e := w.integral(start)
	if e != nil {
		return 0, e
	}
	return finite(clampFraction((integral + strip) / w.width))
}

func checkShadeCommon[T Float](p *FiniteOverhang[T], fin, va, ha T) error {
	if p == nil {
		return invalidInput("overhang", "must not be nil")
	}
	if e := checkPositive("projection", p.Projection); e != nil {
		return e
	}
	for _, a := range []struct {
		name  string
		value T
	}{{"gap", p.Gap}, {"left", p.Left}, {"right", p.Right}, {"fin_projection", fin}} {
		if e := checkNonnegative(a.name, a.value); e != nil {
			return e
		}
	}
	if !isFinite(va) || va < 0 || va >= T(math.Pi/2) {
		return invalidInput("vertical_angle", "must be in [0, pi/2)")
	}
	if !isFinite(ha) || abs(ha) >= T(math.Pi/2) {
		return invalidInput("horizontal_angle", "must have absolute value less than pi/2")
	}
	return nil
}

// OverhangFinsShade returns the shaded area fraction of one window, integrating
// the union of the plate shadow and the side-fin strip. Lengths share one unit;
// angles are radians. Width and height are positive. Plate gaps, extensions and
// finProjection are nonnegative; verticalAngle is in [0,pi/2), horizontalAngle
// in (-pi/2,pi/2). InvalidInputError names the first bad input (width, height,
// then plate and fin fields and angles); NotFiniteError reports overflow.
func OverhangFinsShade[T Float](p *FiniteOverhang[T], finProjection, width, height, verticalAngle, horizontalAngle T) (T, error) {
	if e := positiveInputs([]string{"width", "height"}, width, height); e != nil {
		return 0, e
	}
	if e := checkShadeCommon(p, finProjection, verticalAngle, horizontalAngle); e != nil {
		return 0, e
	}
	t := abs(tan(horizontalAngle))
	fw, e := finite(finProjection * t)
	if e != nil {
		return 0, e
	}
	far := p.Left
	if horizontalAngle > 0 {
		far = p.Right
	}
	w := shadeWindow[T]{p.Projection, p.Gap, far, width, height, tan(verticalAngle), t}
	return w.fraction(fw, 0)
}

// WindowGrid describes identical windows in caller length units. Width and height
// are positive, spacings nonnegative, columns and rows in 1..16777216.
type WindowGrid[T Float] struct {
	WindowWidth, WindowHeight, SpacingX, SpacingY T
	Columns, Rows                                 uint32
}

func checkWindowGrid[T Float](g *WindowGrid[T]) error {
	if g == nil {
		return invalidInput("grid", "must not be nil")
	}
	if e := positiveInputs([]string{"window_width", "window_height"}, g.WindowWidth, g.WindowHeight); e != nil {
		return e
	}
	if e := checkNonnegative("spacing_x", g.SpacingX); e != nil {
		return e
	}
	if e := checkNonnegative("spacing_y", g.SpacingY); e != nil {
		return e
	}
	for _, v := range []struct {
		name string
		n    uint32
	}{{"columns", g.Columns}, {"rows", g.Rows}} {
		if v.n == 0 || v.n > 16777216 {
			return invalidInput(v.name, "must be in 1..=16777216")
		}
	}
	return nil
}

func gridShadeSize[T Float](g *WindowGrid[T], out []T) error {
	required := uint64(g.Columns) * uint64(g.Rows)
	if required > uint64(^uint(0)>>1) {
		return &NotFiniteError{}
	}
	if len(out) < int(required) {
		return &BufferTooSmallError{int(required)}
	}
	return nil
}

// WindowGridShade writes shaded areas by row from the top, left to right, and
// returns their sum in squared caller units. It uses one overhang and fins at
// the grid edges. Angles and plate fields follow OverhangFinsShade. Grid fields
// are checked first, then plate, fin and angles. InvalidInputError names a bad
// input; NotFiniteError reports overflow. BufferTooSmallError gives rows*columns
// and leaves out unchanged. Other errors can leave a partially written slice.
func WindowGridShade[T Float](p *FiniteOverhang[T], finProjection T, g *WindowGrid[T], verticalAngle, horizontalAngle T, out []T) (T, error) {
	if e := checkWindowGrid(g); e != nil {
		return 0, e
	}
	if e := checkShadeCommon(p, finProjection, verticalAngle, horizontalAngle); e != nil {
		return 0, e
	}
	if e := gridShadeSize(g, out); e != nil {
		return 0, e
	}
	t := abs(tan(horizontalAngle))
	fw, e := finite(finProjection * t)
	if e != nil {
		return 0, e
	}
	right := horizontalAngle > 0
	base := p.Left
	if right {
		base = p.Right
	}
	sx, sy := g.WindowWidth+g.SpacingX, g.WindowHeight+g.SpacingY
	v, total := tan(verticalAngle), T(0)
	i := 0
	for r := range g.Rows {
		gap, e := finite(p.Gap + T(T(r)*sy))
		if e != nil {
			return 0, e
		}
		for c := range g.Columns {
			beyond := c
			if right {
				beyond = g.Columns - 1 - c
			}
			offset, e := finite(T(beyond) * sx)
			if e != nil {
				return 0, e
			}
			w := shadeWindow[T]{p.Projection, gap, base + offset, g.WindowWidth, g.WindowHeight, v, t}
			fraction, e := w.fraction(fw, offset)
			if e != nil {
				return 0, e
			}
			area := fraction * g.WindowWidth * g.WindowHeight
			total, e = finite(total + area)
			if e != nil {
				return 0, e
			}
			out[i] = area
			i++
		}
	}
	return total, nil
}
