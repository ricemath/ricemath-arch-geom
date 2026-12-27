# Methods of the module `roof`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## gable_end_area

What it calculates: the hip or valley of two roof planes over a square corner (lengths, pitch, plan angle, dihedral), the area of a roof plane, the gable end area.

Equation (symbols and units are in the spec `spec/roof.yaml`): ra = H / pa, rb = H / pb; plan = hypot(ra, rb); length = hypot(plan, H); pitch H / plan; plan angle atan2(pb, pa); dihedral atan(sqrt(pa^2 + pb^2 + pa^2 pb^2)); area A sqrt(1 + p^2); gable s^2 p / 4

Range and errors: rise, pitches of hip_valley, plan area, span finite and > 0; other pitches finite and >= 0; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the gable end is a triangle with the base `s` (the span). The roof pitch `p` gives the half base `s/2` a rise of `p s/2`, which is the height of the triangle. The area is `(1/2) s (p s/2) = s^2 p/4`, the code.

Source: derived in this repository from elementary geometry; no source text was read.

## hip_valley

What it calculates: the hip or valley of two roof planes over a square corner (lengths, pitch, plan angle, dihedral), the area of a roof plane, the gable end area.

Equation (symbols and units are in the spec `spec/roof.yaml`): ra = H / pa, rb = H / pb; plan = hypot(ra, rb); length = hypot(plan, H); pitch H / plan; plan angle atan2(pb, pa); dihedral atan(sqrt(pa^2 + pb^2 + pa^2 pb^2)); area A sqrt(1 + p^2); gable s^2 p / 4

Range and errors: rise, pitches of hip_valley, plan area, span finite and > 0; other pitches finite and >= 0; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: take two roof planes over a right-angled corner with the heights `z = pa x` and `z = pb y`, where `x` and `y` are the distances inward from the two eaves. They meet where `pa x = pb y`. At the height `H` this gives `x = ra = H/pa` and `y = rb = H/pb`. The plan length of the hip is `hypot(ra, rb)`, the true length is `hypot(plan, H)` (Pythagoras in the vertical plane through the hip) and the hip pitch is `H/plan`. In the coordinates above `y/x = pa/pb`; the code measures the plan angle from the other axis, so it returns `atan2(pb, pa)` (the angle between the hip and the eave of the plane with the pitch `pa`; for equal pitches 45 degrees). The upward normals are `na = (-pa, 0, 1)` and `nb = (0, -pb, 1)` (gradients of the heights with the sign changed). Then `na . nb = 1` and `na x nb = (pb, pa, pa pb)` with the norm `sqrt(pa^2 + pb^2 + pa^2 pb^2)`. The angle between the planes has `tan = |na x nb| / (na . nb) = sqrt(pa^2 + pb^2 + pa^2 pb^2)`; this is the dihedral value of the code.

Source: derived in this repository from elementary geometry; no source text was read.

## hip_valley_at_corner

What it calculates: hip or valley intersection of roof planes over any interior plan corner angle.

Equation (symbols and units are in the spec `spec/roof_corner.yaml`): ra=rise/pitch_a; rb=rise/pitch_b; x=(rb+ra*cos(corner))/sin(corner); plan=hypot(x,ra); length=hypot(plan,rise); pitch=rise/plan; angle=atan2(ra,x); dihedral=atan2(norm(cross(na,nb)),dot(na,nb))

Range and errors: rise and pitches finite and positive; corner finite in (0, T::PI); nonfinite intermediates or results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: eave `a` is the `x` axis; plane `a` has the height `pa` times the distance from eave `a`. Eave `b` starts at the same corner with the direction `(cos c, sin c)`, `c` the corner angle in `(0, pi)`. The point of the hip at the height `rise` has the distance `ra = rise/pa` from eave `a` (so `y = ra`) and `rb = rise/pb` from eave `b`. Write the point as `(x, ra)`. Its signed distance from the line `b` is `x sin c - ra cos c`, which is set equal to `rb`; so `x = (rb + ra cos c)/sin c`. Plan length `hypot(x, ra)`, true length `hypot(plan, rise)`, pitch `rise/plan` and plan angle from eave `a` `atan2(ra, x)`. For the dihedral angle the normals are the heights' gradients with the sign changed: `na = (0, -pa, 1)` and `nb = pb (-sin c, cos c, 0) + (0, 0, 1)` (the height of plane `b` is `pb (x sin c - y cos c)`, so its negative gradient is `pb (-sin c, cos c)`). The angle between two vectors is `atan2(|na x nb|, na . nb)`, which is the code. For `c = pi/2` the result is that of `hip_valley`.

Source: derived in this repository from elementary geometry; no source text was read.

## roof_surface_area

What it calculates: the hip or valley of two roof planes over a square corner (lengths, pitch, plan angle, dihedral), the area of a roof plane, the gable end area.

Equation (symbols and units are in the spec `spec/roof.yaml`): ra = H / pa, rb = H / pb; plan = hypot(ra, rb); length = hypot(plan, H); pitch H / plan; plan angle atan2(pb, pa); dihedral atan(sqrt(pa^2 + pb^2 + pa^2 pb^2)); area A sqrt(1 + p^2); gable s^2 p / 4

Range and errors: rise, pitches of hip_valley, plan area, span finite and > 0; other pitches finite and >= 0; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: a plane with the pitch `p` has the height `z = p x`. Its area element over the plan element `dA` is `|(-p, 0, 1)| dA = sqrt(1 + p^2) dA`, the length of the normal vector with the unit `z` part. The pitch is constant, so the area is `A sqrt(1 + p^2)` for the plan area `A`. The code returns this value.

Source: derived in this repository from elementary geometry; no source text was read.
