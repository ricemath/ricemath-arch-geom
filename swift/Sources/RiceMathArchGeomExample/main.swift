import RiceMathArchGeom

// A roof with a rise of 3 and a run of 4: angle and rafter length.
let angle = try pitchAngle(rise: 3.0, run: 4.0)
let rafter = try rafterLength(run: 4.0, pitch: 0.75)
print("angle in radians: \(angle)")
print("rafter length: \(rafter)")

// A stair for a total rise of 2.8, with a largest riser of 0.18 and a tread of 0.28.
let stair = try stairLayout(totalRise: 2.8, maxRiser: 0.18, tread: 0.28)
print("risers: \(stair.risers), riser height: \(stair.riser)")

// The same slope with a standard deviation on each input.
let measured = try pitchAngle(
    rise: Measured(value: 3.0, stdDev: 0.01), run: Measured(value: 4.0, stdDev: 0.01))
print("measured angle: \(measured.value) +/- \(measured.stdDev), note: \(measured.noteText ?? "none")")

// An input that is not allowed gives an error with the name of the input.
do {
    _ = try pitchAngle(rise: -1.0, run: 4.0)
} catch let error as ArchGeomError {
    print("error kind: \(error.kind.name), field: \(error.field)")
}
