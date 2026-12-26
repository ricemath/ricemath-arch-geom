# Methods of the module `pitch`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## pitch_angle

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry (pitch, slope factor, common rafter), as in carpentry and building construction texts (not read). Nobody read it (read: none).

## pitch_from_angle

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry (pitch, slope factor, common rafter), as in carpentry and building construction texts (not read). Nobody read it (read: none).

## rafter_length

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry (pitch, slope factor, common rafter), as in carpentry and building construction texts (not read). Nobody read it (read: none).

## slope_factor

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry (pitch, slope factor, common rafter), as in carpentry and building construction texts (not read). Nobody read it (read: none).
