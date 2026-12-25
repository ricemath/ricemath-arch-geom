# Methods of the module `polygon_clip`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## polygon_clip_convex

What it calculates: closed half-plane and convex polygon cuts; length units for coordinates, dimensionless indices and counts.

Equation (symbols and units are in the spec `spec/polygon_clip.yaml`): d(p)=cross(a,b,p); t=d(p)/(d(p)-d(q)); repeated half-plane intersection

Range and errors: finite simple rings, either orientation; no consecutive collinear points, repeated closing point, or touching edges; exact predicates in T; buffer errors give needed counts; disconnected clipping is rejected.

Steps of the code: not yet written here (gap).

Source: elementary determinant geometry and ear clipping, derived without reading source text. This repository derives it; the full derivation is not yet written (gap).

## polygon_clip_half_plane

What it calculates: closed half-plane and convex polygon cuts; length units for coordinates, dimensionless indices and counts.

Equation (symbols and units are in the spec `spec/polygon_clip.yaml`): d(p)=cross(a,b,p); t=d(p)/(d(p)-d(q)); repeated half-plane intersection

Range and errors: finite simple rings, either orientation; no consecutive collinear points, repeated closing point, or touching edges; exact predicates in T; buffer errors give needed counts; disconnected clipping is rejected.

Steps of the code: not yet written here (gap).

Source: elementary determinant geometry and ear clipping, derived without reading source text. This repository derives it; the full derivation is not yet written (gap).
