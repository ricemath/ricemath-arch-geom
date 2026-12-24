package archgeom_test

import (
	"fmt"
	"math"

	archgeom "ricemath.com/arch-geom"
)

func ExamplePitchAngleU() {
	// uncertain-docs:start
	plain, err := archgeom.PitchAngle(3.0, 12.0)
	fmt.Printf("plain: %.6f %v\n", plain, err)

	rise := archgeom.Measured[float64]{Value: 3.0, StdDev: 0.1}
	run := archgeom.Measured[float64]{Value: 12.0, StdDev: 0.2}
	u, err := archgeom.PitchAngleU(rise, run)
	fmt.Printf("uncertain: %.6f std_dev=%.6f %v\n", u.Value, u.StdDev, err)
	// uncertain-docs:end
	fmt.Println(math.Float64bits(plain) == math.Float64bits(u.Value))

	// Output:
	// plain: 0.244979 <nil>
	// uncertain: 0.244979 std_dev=0.008769 <nil>
	// true
}
