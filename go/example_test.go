package archgeom_test

import (
	"errors"
	"fmt"

	archgeom "github.com/ricemath/ricemath-arch-geom-rust/go"
)

func ExamplePitchAngle() {
	// docs:start
	angle, err := archgeom.PitchAngle(0.0, 1.0)
	fmt.Printf("pitch_angle(0, 1): angle=%.10g err=%v\n", angle, err)
	// docs:end
	// Output:
	// X
}

func ExampleArcFromChordRise() {
	a, err := archgeom.ArcFromChordRise(4.0, 0.5)
	fmt.Printf("arc_from_chord_rise(4, 0.5): radius=%.10g angle=%.10g arc=%.10g area=%.10g err=%v\n",
		a.Radius, a.Angle, a.ArcLength, a.Area, err)
	// Output:
	// X
}

func ExampleNewCurvedRampSlopes() {
	r, err := archgeom.NewCurvedRampSlopes(1.0, 1.2, 3.0, 2.0)
	fmt.Printf("curved_ramp_slopes(1, 1.2, 3, 2): inner=%.10g centre=%.10g outer=%.10g length=%.10g err=%v\n",
		r.Inner, r.Centre, r.Outer, r.CentreLength, err)
	// Output:
	// X
}

func ExampleNewShadowAngles() {
	s, err := archgeom.NewShadowAngles(0.1, 2.5, 3.14)
	fmt.Printf("shadow_angles(0.1, 2.5, 3.14): horizontal=%.10g vertical=%.10g facing=%t err=%v\n",
		s.Horizontal, s.Vertical, s.Facing, err)
	// Output:
	// X
}

func Example_errors() {
	// docs:start
	_, err := archgeom.PitchAngle(-1.0, 1.0)
	var invalid *archgeom.InvalidInputError
	fmt.Println(errors.Is(err, archgeom.ErrInvalidInput), errors.Is(err, archgeom.ErrNotFinite))
	if errors.As(err, &invalid) {
		fmt.Printf("name=%s reason=%q\n", invalid.Name, invalid.Reason)
	}
	fmt.Println(err)
	// docs:end
	// Output:
	// X
}
