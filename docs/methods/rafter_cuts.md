# Methods of the module `rafter_cuts`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## rafter_cuts

What it calculates: backing and side-cut angles of a hip or valley rafter over a right-angle corner.

Equation (symbols and units are in the spec `spec/rafter_cuts.yaml`): d=(pa,pb,pa*pb); n0=(-pa^2*pb,-pa*pb^2,pa^2+pb^2); backing=angle(n0,plane normal); side cut=pi/2-angle(jack direction,d)

Range and errors: pitch_a and pitch_b finite and greater than 0; angles in radians; NotFinite when a result overflows.

Steps of the code: not yet written here (gap).

Source: Method derived from plane and line geometry in the module doc: rafter_cuts; no source text read. This repository derives it; the full derivation is not yet written (gap).
