/* C name, Excel ID, scalar shape, function help with units. */
UDF(pitch_angle, PITCH_ANGLE, TWO, "The angle of a slope from its rise and run; lengths in one unit, result in radians.")
UDF(pitch_from_angle, PITCH_FROM_ANGLE, ONE, "The pitch (rise / run) of a slope at an angle in radians; result without unit.")
UDF(slope_factor, SLOPE_FACTOR, ONE, "The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run; pitch without unit.")
UDF(rafter_length, RAFTER_LENGTH, TWO, "The length of a common rafter over a horizontal run; result in the unit of run, pitch without unit.")
