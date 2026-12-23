package main
import ("fmt"; "errors"; archgeom "ricemath.com/arch-geom")
func main() {
{
angle, err := archgeom.PitchAngle(0.0, 1.0)
	fmt.Printf("pitch_angle(0, 1): angle=%.10g err=%v\n", angle, err)

}
{
_, err := archgeom.PitchAngle(-1.0, 1.0)
	var invalid *archgeom.InvalidInputError
	fmt.Println(errors.Is(err, archgeom.ErrInvalidInput), errors.Is(err, archgeom.ErrNotFinite))
	if errors.As(err, &invalid) {
		fmt.Printf("name=%s reason=%q\n", invalid.Name, invalid.Reason)
	}
	fmt.Println(err)

}
{
value, err := archgeom.PitchAngle(3.0, 12.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.PitchFromAngle(0.4)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.SlopeFactor(0.5)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.RafterLength(4.0, 0.75)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
result, err := archgeom.NewStairLayout(2.8, 0.18, 0.28)
fmt.Printf("risers=%d riser=%.4f treads=%d total_run=%.4f angle=%.4f nosing_line=%.4f step_sum=%.4f err=%v\n", result.Risers, result.Riser, result.Treads, result.TotalRun, result.Angle, result.NosingLine, result.StepSum, err)

}
{
result, err := archgeom.NewStairCheck(0.175, 0.28, &archgeom.StairLimits[float64]{RiserMin: 0.1, RiserMax: 0.2, TreadMin: 0.25, TreadMax: 0.4, StepSumMin: 0.6, StepSumMax: 0.65})
fmt.Printf("riser_ok=%t tread_ok=%t step_sum_ok=%t all_ok=%t err=%v\n", result.RiserOk, result.TreadOk, result.StepSumOk, result.AllOk(), err)

}
{
result, err := archgeom.NewSpiralStairLayout(2.8, 0.2, 6.2832, 0.6)
fmt.Printf("risers=%d riser=%.4f treads=%d tread_angle=%.4f walkline_tread=%.4f walkline_angle=%.4f rise_per_turn=%.4f err=%v\n", result.Risers, result.Riser, result.Treads, result.TreadAngle, result.WalklineTread, result.WalklineAngle, result.RisePerTurn, err)

}
{
result, err := archgeom.NewRampLayout(1.2, 0.0833, 0.76, 1.5)
fmt.Printf("runs=%d run_rise=%.4f run_length=%.4f slope_length=%.4f total_length=%.4f angle=%.4f err=%v\n", result.Runs, result.RunRise, result.RunLength, result.SlopeLength, result.TotalLength, result.Angle, err)

}
{
result, err := archgeom.NewRampCheck(0.5, 6.0, 0.0833, 0.76)
fmt.Printf("slope_ok=%t rise_ok=%t all_ok=%t err=%v\n", result.SlopeOk, result.RiseOk, result.AllOk(), err)

}
{
result, err := archgeom.NewCurvedRampSlopes(0.6, 1.5708, 5.0, 1.5)
fmt.Printf("inner=%.4f centre=%.4f outer=%.4f centre_length=%.4f err=%v\n", result.Inner, result.Centre, result.Outer, result.CentreLength, err)

}
{
value, err := archgeom.ResultantSlope(0.05, 0.02)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
result, err := archgeom.NewPolygonProps([][2]float64{{0, 0}, {4, 0}, {4, 3}, {0, 3}})
fmt.Printf("area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=%v\n", result.Area, result.SignedArea, result.Perimeter, result.Cx, result.Cy, err)

}
{
value, err := archgeom.PolygonVolumeUnderPlane([][2]float64{{0, 0}, {4, 0}, {4, 3}, {0, 3}}, 1.0, 0.1, 0.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
result, err := archgeom.PolygonWithHolesProps([][2]float64{{0, 0}, {10, 0}, {10, 10}, {0, 10}}, [][][2]float64{{{4, 4}, {6, 4}, {6, 6}, {4, 6}}})
fmt.Printf("area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=%v\n", result.Area, result.SignedArea, result.Perimeter, result.Cx, result.Cy, err)

}
{
value, err := archgeom.GridVolume([]float64{1, 2, 3, 4}, 2, 1.0, 1.0, 0.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.TruncatedPrismVolume([3][2]float64{{0, 0}, {4, 0}, {0, 3}}, [3]float64{1, 2, 3})
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.PrismoidalVolume(10.0, 12.0, 14.0, 6.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.AverageEndAreaVolume(10.0, 14.0, 6.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.FrustumVolume(4.0, 9.0, 3.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.ConeFrustumVolume(1.0, 2.0, 3.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.SphericalCapVolume(2.0, 1.0)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
result, err := archgeom.NewHipValley(3.0, 0.5, 0.5)
fmt.Printf("plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=%v\n", result.PlanLength, result.Length, result.Pitch, result.PlanAngle, result.Dihedral, err)

}
{
result, err := archgeom.HipValleyAtCorner(3.0, 0.5, 0.75, 1.5708)
fmt.Printf("plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=%v\n", result.PlanLength, result.Length, result.Pitch, result.PlanAngle, result.Dihedral, err)

}
{
value, err := archgeom.RoofSurfaceArea(100.0, 0.5)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.GableEndArea(8.0, 0.5)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
result, err := archgeom.NewShadowAngles(0.6, 0.5, 0.0)
fmt.Printf("horizontal=%.4f vertical=%.4f facing=%t err=%v\n", result.Horizontal, result.Vertical, result.Facing, err)

}
{
value, err := archgeom.OverhangShade(1.0, 0.2, 2.0, 0.8)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.OverhangProjection(0.2, 2.0, 0.8, 0.5)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.FinShade(0.5, 0.1, 1.5, 0.6)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
value, err := archgeom.FiniteOverhangShade(&archgeom.FiniteOverhang[float64]{Projection: 1, Gap: 0.2, Left: 0.3, Right: 0.3}, 2.0, 2.0, 0.8, 0.3)
fmt.Printf("value=%.6f err=%v\n", value, err)

}
{
result, err := archgeom.ArcFromChordRise(6.0, 1.0)
fmt.Printf("radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=%v\n", result.Radius, result.Angle, result.Chord, result.Rise, result.ArcLength, result.Area, err)

}
{
result, err := archgeom.ArcFromRadiusAngle(5.0, 1.0)
fmt.Printf("radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=%v\n", result.Radius, result.Angle, result.Chord, result.Rise, result.ArcLength, result.Area, err)

}
{
v, err := archgeom.NewWinderTread(1.5707963267948966, 1.0, 3.0, 1.5)
fmt.Printf("%.1f %.1f %.1f %.1f %v\n", v.NarrowWidth, v.WalklineWidth, v.WideWidth, v.Area, err)

}
{
v, err := archgeom.FlightClearHeight(3.0, 4.0, 2.0, 5.0)
fmt.Printf("%.1f %.1f %v\n", v.Vertical, v.Normal, err)

}
{
v, err := archgeom.WinderClearHeight(1.5, 1.0, 0.75, 4.0)
fmt.Printf("%.1f %v\n", v, err)

}
{
v, err := archgeom.HeadroomOpeningStart(3.0, 4.0, 5.0, 3.5)
fmt.Printf("%.1f %v\n", v, err)

}
{
v, err := archgeom.StairLandings(3.0, 0.25, 1.5, 0.25, 1.0)
fmt.Printf("%d %d %d %.1f %v\n", v.Risers, v.Flights, v.Landings, v.TotalRun, err)

}
{
v, err := archgeom.NewRafterCuts(1.0, 1.0)
fmt.Printf("%.6f %.6f %.6f %.6f %v\n", v.BackingA, v.BackingB, v.SideCutA, v.SideCutB, err)

}
{
out := make([]archgeom.RafterGroup[float64], 3)
n, err := archgeom.HipRoofFraming(10.0, 6.0, 0.75, 2.0, out)
fmt.Printf("%d %d %.2f %v\n", n, out[0].Count, out[0].Length, err)

}
{
p := &archgeom.FiniteOverhang[float64]{Projection: 1}
v, err := archgeom.OverhangFinsShade(p, 0.5, 2.0, 3.0, 0.0, 0.7853981633974483)
fmt.Printf("%.2f %v\n", v, err)

}
{
p := &archgeom.FiniteOverhang[float64]{Projection: 1}
g := &archgeom.WindowGrid[float64]{WindowWidth: 2, WindowHeight: 3, Columns: 1, Rows: 1}
out := make([]float64, 1)
v, err := archgeom.WindowGridShade(p, 0.5, g, 0.0, 0.7853981633974483, out)
fmt.Printf("%.2f %.2f %v\n", v, out[0], err)

}
}
