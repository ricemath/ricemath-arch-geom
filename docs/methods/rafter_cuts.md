# Methods of the module `rafter_cuts`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## rafter_cuts

What it calculates: backing and side-cut angles of a hip or valley rafter over a right-angle corner.

Equation (symbols and units are in the spec `spec/rafter_cuts.yaml`): d=(pa,pb,pa*pb); n0=(-pa^2*pb,-pa*pb^2,pa^2+pb^2); backing=angle(n0,plane normal); side cut=pi/2-angle(jack direction,d)

Range and errors: pitch_a and pitch_b finite and greater than 0; angles in radians; NotFinite when a result overflows.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the two planes are as in `hip_valley` (heights `pa` and `pb` times the distance from the eave); the plane normals are `na = (0, -pa, 1)` and `nb = (-pb, 0, 1)` in the axis naming of the code. The hip lies along the plan direction where the two heights are equal, which with the naming of the code is `(x, y) proportional to (pa, pb)`; the height gained there is `pa pb`, so the direction is `d = (pa, pb, pa pb)`. Check that `d` lies in both planes: `na . d = -pa pb + pa pb = 0` and `nb . d = -pa pb + pa pb = 0`. The plane normals are at right angles to `d`, as the code needs. A vertical plane holds the hip; its upper perpendicular to `d` in that plane is `n0 = (-pa^2 pb, -pa pb^2, pa^2 + pb^2)`. Check: `n0 . d = -pa^3 pb - pa pb^3 + pa pb (pa^2 + pb^2) = 0`, and `n0` has the components `(-pa pb)(pa, pb)` in plan and the positive vertical part, so it is in the vertical plane through `d`, pointing up. The backing angle is the angle between `n0` (the square top of the hip) and the roof plane normal; the code computes `angle(n0, na)` and `angle(n0, nb)`, where `angle(u, v) = atan2(|u x v|, u . v)`. The side cut of a jack rafter is the complement of the angle between the jack direction and `d`; the jack of plane `a` runs along `(0, 1, pa)` (in plane `a`: `na . (0, 1, pa) = -pa + pa = 0`) and that of plane `b` along `(1, 0, pb)` (`nb . (1, 0, pb) = -pb + pb = 0`). So `side_cut = pi/2 - angle(jack, d)`.

Source: derived in this repository from elementary geometry; no source text was read.
