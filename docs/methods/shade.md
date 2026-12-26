# Methods of the module `shade`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## fin_shade

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: not yet written here (gap).

Source: Shadow angle geometry of overhangs and fins (horizontal and vertical shadow angles), as in building physics and architectural texts (not read). Nobody read it (read: none).

## finite_overhang_shade

What it calculates: window area fraction shaded by a finite overhang with side extensions.

Equation (symbols and units are in the spec `spec/finite_overhang.yaml`): v=tan(vertical); t=abs(tan(horizontal)); e=right for positive horizontal, left otherwise; integrate clamp((min(projection,(width+e-x)/t)*v-gap)/height,0,1) over x in [0,width], divide by width; t=0 uses infinite overhang

Range and errors: projection, width, height finite positive; gap, left, right finite nonnegative; vertical in [0,pi/2), horizontal in (-pi/2,pi/2); checked intermediate overflow gives NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary projection and integration of the stated plate; no source text read. This repository derives it; the full derivation is not yet written (gap).

## overhang_projection

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: not yet written here (gap).

Source: Shadow angle geometry of overhangs and fins (horizontal and vertical shadow angles), as in building physics and architectural texts (not read). Nobody read it (read: none).

## overhang_shade

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: not yet written here (gap).

Source: Shadow angle geometry of overhangs and fins (horizontal and vertical shadow angles), as in building physics and architectural texts (not read). Nobody read it (read: none).

## shadow_angles

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: not yet written here (gap).

Source: Shadow angle geometry of overhangs and fins (horizontal and vertical shadow angles), as in building physics and architectural texts (not read). Nobody read it (read: none).
