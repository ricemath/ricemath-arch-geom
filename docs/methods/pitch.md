# Methods of the module `pitch`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## pitch_angle

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: take the right triangle with the legs `run` and `rise`. By the definition of the tangent `tan(angle) = rise/run = p`. For `run > 0` and `rise >= 0` the function `atan2(rise, run)` returns the angle in `[0, pi/2)` with this tangent, and it is the code. No division is made, so a large `p` does not overflow before the angle is found.

Source: derived in this repository from elementary geometry; no source text was read.

## pitch_from_angle

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the pitch is `p = rise/run`, and in the right triangle with the legs `run` and `rise` the definition of the tangent gives `tan(angle) = rise/run`. So `p = tan(angle)`, the code. The angle must be in `[0, pi/2)` because the tangent is not finite at `pi/2`.

Source: derived in this repository from elementary geometry; no source text was read.

## rafter_length

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the rafter is the hypotenuse of the right triangle with the legs `run` and `rise = p run`. Pythagoras gives the length `sqrt(run^2 + rise^2) = run sqrt(1 + p^2) = run times the slope factor`, the code.

Source: derived in this repository from elementary geometry; no source text was read.

## slope_factor

What it calculates: the angle of a roof pitch, the pitch of an angle, the slope factor and the common rafter length.

Equation (symbols and units are in the spec `spec/pitch.yaml`): angle = atan2(rise, run); pitch = tan(angle); factor = sqrt(1 + p^2); rafter = run sqrt(1 + p^2)

Range and errors: rise, pitch finite and >= 0; run finite and > 0; angle in [0, pi/2); f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: take the right triangle with the legs `run` and `rise = p run`. Pythagoras gives the length `sqrt(run^2 + rise^2) = run sqrt(1 + p^2)`. The slope factor is the length divided by the run, `sqrt(1 + p^2)`. The code returns this, and the area of a plane with the pitch `p` is the plan area times it.

Source: derived in this repository from elementary geometry; no source text was read.
