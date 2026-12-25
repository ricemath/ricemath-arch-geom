# Methods of the module `framing`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## hip_roof_framing

What it calculates: common, hip and jack rafter groups of a hip roof over a rectangle, into a caller buffer.

Equation (symbols and units are in the spec `spec/framing.yaml`): common=(w/2)*sqrt(1+p^2); hip=(w/2)*hypot(sqrt 2,p); jack k=k*s*sqrt(1+p^2), 8 per k with k*s<w/2; commons at x=k*s with w/2<=x<=l-w/2, two sides

Range and errors: length >= width > 0, pitch > 0, spacing > 0 with at most 1000000 spacings along the length; BufferTooSmall gives the needed group count.

Steps of the code: not yet written here (gap).

Source: Method derived from plane and line geometry in the module doc: framing; no source text read. This repository derives it; the full derivation is not yet written (gap).
