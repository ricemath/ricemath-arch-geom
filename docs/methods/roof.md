# Methods of the module `roof`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## gable_end_area

What it calculates: the hip or valley of two roof planes over a square corner (lengths, pitch, plan angle, dihedral), the area of a roof plane, the gable end area.

Equation (symbols and units are in the spec `spec/roof.yaml`): ra = H / pa, rb = H / pb; plan = hypot(ra, rb); length = hypot(plan, H); pitch H / plan; plan angle atan2(pb, pa); dihedral atan(sqrt(pa^2 + pb^2 + pa^2 pb^2)); area A sqrt(1 + p^2); gable s^2 p / 4

Range and errors: rise, pitches of hip_valley, plan area, span finite and > 0; other pitches finite and >= 0; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry of hips and valleys, as in carpentry texts (not read); written from the plane equations z = pa y and z = pb x. Nobody read it (read: none).

## hip_valley

What it calculates: the hip or valley of two roof planes over a square corner (lengths, pitch, plan angle, dihedral), the area of a roof plane, the gable end area.

Equation (symbols and units are in the spec `spec/roof.yaml`): ra = H / pa, rb = H / pb; plan = hypot(ra, rb); length = hypot(plan, H); pitch H / plan; plan angle atan2(pb, pa); dihedral atan(sqrt(pa^2 + pb^2 + pa^2 pb^2)); area A sqrt(1 + p^2); gable s^2 p / 4

Range and errors: rise, pitches of hip_valley, plan area, span finite and > 0; other pitches finite and >= 0; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry of hips and valleys, as in carpentry texts (not read); written from the plane equations z = pa y and z = pb x. Nobody read it (read: none).

## hip_valley_at_corner

What it calculates: hip or valley intersection of roof planes over any interior plan corner angle.

Equation (symbols and units are in the spec `spec/roof_corner.yaml`): ra=rise/pitch_a; rb=rise/pitch_b; x=(rb+ra*cos(corner))/sin(corner); plan=hypot(x,ra); length=hypot(plan,rise); pitch=rise/plan; angle=atan2(ra,x); dihedral=atan2(norm(cross(na,nb)),dot(na,nb))

Range and errors: rise and pitches finite and positive; corner finite in (0, T::PI); nonfinite intermediates or results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary intersection of the two stated planes; no source text read. This repository derives it; the full derivation is not yet written (gap).

## roof_surface_area

What it calculates: the hip or valley of two roof planes over a square corner (lengths, pitch, plan angle, dihedral), the area of a roof plane, the gable end area.

Equation (symbols and units are in the spec `spec/roof.yaml`): ra = H / pa, rb = H / pb; plan = hypot(ra, rb); length = hypot(plan, H); pitch H / plan; plan angle atan2(pb, pa); dihedral atan(sqrt(pa^2 + pb^2 + pa^2 pb^2)); area A sqrt(1 + p^2); gable s^2 p / 4

Range and errors: rise, pitches of hip_valley, plan area, span finite and > 0; other pitches finite and >= 0; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Roof framing geometry of hips and valleys, as in carpentry texts (not read); written from the plane equations z = pa y and z = pb x. Nobody read it (read: none).
