# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors); route X values (float64 plain forms) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | imported by the generator for its version line and, in `tools/oracle/gen_grid_volume.py`, `scipy.integrate.trapezoid` gives route X grid-volume values (values only; its source was not read) |
| Textbooks of plane and solid geometry, trigonometry, roof framing, stair and ramp geometry and building shading geometry | as published | books (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |

The Rust code is written new from the mathematics: `atan2`, `tan` and `hypot` of a pitch, the ceiling of
the total rise over the largest step, the shoelace sums of a polygon about its first vertex, the
prismoidal, average end area, frustum and cap volumes, the plane equations `z = pa y` and `z = pb x` of a
hip, the projection of the sun ray on the vertical plane normal to a wall, and the chord-rise relation
`tan(angle / 4) = 2 rise / chord` of a circular arc with the series of `angle - sin(angle)`. Each relation
was checked by an independent mpmath route before it was written in a stub (largest difference 2e-54 of
the value over 634 values).

The oracle Python environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) is the owner-approved oracle
environment of 2026-11-30. Its packages were called for values only; their source was not read to write
the Rust code. The other packages of that environment (fluids, ht, gsw, acoustics, miepython) were not
used: none of them has these functions. There is no independent package for these functions in that
environment, so route X is numpy and math only.

No building code or design standard (IBC, IRC, ADA standards, AISC, ACI, Eurocode, ASCE 7, ISO) was read
or used, and no limit, table, factor or clause of one is in this repository (owner decision D13). No code
of a CAD, BIM, takeoff, stair, roof or solar program was read or copied for this repository.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of a CAD or takeoff program while writing this repository. Nothing was downloaded.

## Citations

The table gives the sources that `spec/*.yaml` cites. No source text was read, so the read state of
each source is `none`.

| Subject or source | Used for | Locator | Read |
|---|---|---|---|
| Roof framing geometry (pitch, slope factor, common rafter), as in carpentry and building construction texts | pitch and rafter | missing | none |
| Roof framing geometry of hips and valleys, as in carpentry texts | roof functions, written from the plane equations | missing | none |
| Stair geometry (riser and tread, the 2R + T step rule attributed to Blondel), as in architectural texts | stairs | missing | none |
| Ramp geometry (slope, runs and landings), as in architectural texts | ramps | missing | none |
| Green's theorem and the shoelace (surveyor's) formula | polygons | missing | none |
| Elementary plane and solid geometry and trigonometry (textbook relations) | volumes and arcs | missing | none |
| Shadow angle geometry of overhangs and fins (horizontal and vertical shadow angles), as in building physics and architectural texts | shading | missing | none |
| mpmath 1.4.1 (BSD-3-Clause) | route O and S values only | called, source not read | none |
| numpy 2.5.5 (BSD-3-Clause) | route X values and the float mirror only | called, source not read | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
