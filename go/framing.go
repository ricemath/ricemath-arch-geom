package archgeom

import (
	"errors"
	"fmt"
	"math"
)

// ErrBufferTooSmall identifies a caller output slice that cannot hold the result.
var ErrBufferTooSmall = errors.New("output buffer too small")

// BufferTooSmallError gives the required slice length. No result is written.
type BufferTooSmallError struct{ Needed int }

func (e *BufferTooSmallError) Error() string {
	return fmt.Sprintf("output buffer too small: need %d", e.Needed)
}

// Is matches ErrBufferTooSmall, including through a wrapped error.
func (e *BufferTooSmallError) Is(target error) bool { return target == ErrBufferTooSmall }

// RafterCuts holds backing and jack side-cut angles in radians for roof planes A and B.
type RafterCuts[T Float] struct{ BackingA, BackingB, SideCutA, SideCutB T }

type cutVector[T Float] struct{ x, y, z T }

func cutAngle[T Float](u, v cutVector[T]) T {
	c := cutVector[T]{T(u.y*v.z) - u.z*v.y, T(u.z*v.x) - u.x*v.z, T(u.x*v.y) - u.y*v.x}
	dot := T(T(u.x*v.x)+u.y*v.y) + u.z*v.z
	return atan2(hypot(hypot(c.x, c.y), c.z), dot)
}

// NewRafterCuts computes backing and side-cut angles over a right-angle corner
// from the angles between the hip direction and roof-plane normals. Pitches
// are positive finite rise/run ratios. InvalidInputError names pitch_a then
// pitch_b; NotFiniteError reports overflow. Results are in radians.
func NewRafterCuts[T Float](pitchA, pitchB T) (RafterCuts[T], error) {
	if e := positiveInputs([]string{"pitch_a", "pitch_b"}, pitchA, pitchB); e != nil {
		return RafterCuts[T]{}, e
	}
	pa, pb := pitchA, pitchB
	d := cutVector[T]{pa, pb, pa * pb}
	n := cutVector[T]{-(pa * pa * pb), -(pa * pb * pb), T(pa*pa) + pb*pb}
	v := RafterCuts[T]{cutAngle(n, cutVector[T]{0, -pa, 1}), cutAngle(n, cutVector[T]{-pb, 0, 1}), T(math.Pi/2) - cutAngle(cutVector[T]{0, 1, pa}, d), T(math.Pi/2) - cutAngle(cutVector[T]{1, 0, pb}, d)}
	return v, finiteFields(v.BackingA, v.BackingB, v.SideCutA, v.SideCutB)
}

// RafterKind identifies common, hip and jack groups in a framing list.
type RafterKind uint8

const (
	// RafterCommon runs from the eave to the ridge.
	RafterCommon RafterKind = iota
	// RafterHip runs from a corner to the ridge end.
	RafterHip
	// RafterJack runs from the eave to a hip.
	RafterJack
)

// RafterGroup holds a kind, count and slope length in caller length units.
type RafterGroup[T Float] struct {
	Kind   RafterKind
	Count  uint32
	Length T
}

// HipRoofFraming writes common and hip groups, then eight jacks per spacing step.
// It returns the number of groups. Length, width, pitch and spacing must be
// positive finite values; width cannot exceed length and length/spacing cannot
// exceed 1000000. Lengths share one unit; pitch is rise/run. InvalidInputError
// names the first invalid argument; NotFiniteError reports overflow. A short
// output slice returns BufferTooSmallError without writing; other errors may
// leave a partial result. Jack length at step k is k*spacing*sqrt(1+pitch*pitch).
func HipRoofFraming[T Float](length, width, pitch, spacing T, out []RafterGroup[T]) (int, error) {
	if e := checkPositive("length", length); e != nil {
		return 0, e
	}
	if e := checkPositive("width", width); e != nil {
		return 0, e
	}
	if width > length {
		return 0, invalidInput("width", "must not exceed length")
	}
	if e := positiveInputs([]string{"pitch", "spacing"}, pitch, spacing); e != nil {
		return 0, e
	}
	steps, e := finite(length / spacing)
	if e != nil {
		return 0, e
	}
	if steps > 1000000 {
		return 0, invalidInput("spacing", "too small: over 1000000 spacings fit")
	}
	half := width * T(.5)
	top := length - half
	commons, jacks := uint32(0), uint32(0)
	for k, x := T(0), T(0); x <= top; {
		if x >= half {
			commons++
		} else if x > 0 {
			jacks++
		}
		k++
		x = k * spacing
	}
	needed := 2 + int(jacks)
	if len(out) < needed {
		return 0, &BufferTooSmallError{needed}
	}
	slope := sqrt(T(1) + pitch*pitch)
	common, e := finite(half * slope)
	if e != nil {
		return 0, e
	}
	hip, e := finite(half * hypot(sqrt(T(2)), pitch))
	if e != nil {
		return 0, e
	}
	out[0] = RafterGroup[T]{RafterCommon, 2 * commons, common}
	out[1] = RafterGroup[T]{RafterHip, 4, hip}
	for i := range int(jacks) {
		v, e := finite(T(i+1) * spacing * slope)
		if e != nil {
			return 0, e
		}
		out[i+2] = RafterGroup[T]{RafterJack, 8, v}
	}
	return needed, nil
}
