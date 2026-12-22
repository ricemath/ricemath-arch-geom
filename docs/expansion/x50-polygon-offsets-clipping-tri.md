# X50: polygon offsets, clipping, triangulation

Rust triangulation and clipping are implemented with caller-owned buffers and no allocation.
All coordinates have one caller-selected length unit; output counts and indices are unitless.
Both f32 and f64 evaluate in their own type. No source text was read.

## Rust signatures for later language rows

```rust
pub fn polygon_triangulate<T: Float>(vertices: &[[T; 2]], output: &mut [[usize; 3]], scratch: &mut [usize]) -> Result<usize, PolygonToolsError>;
pub fn polygon_clip_half_plane<T: Float>(vertices: &[[T; 2]], line_start: [T; 2], line_end: [T; 2], output: &mut [[T; 2]]) -> Result<usize, PolygonToolsError>;
pub fn polygon_clip_convex<T: Float>(vertices: &[[T; 2]], clip: &[[T; 2]], output: &mut [[T; 2]], scratch_a: &mut [[T; 2]], scratch_b: &mut [[T; 2]]) -> Result<usize, PolygonToolsError>;
```

`PolygonToolsError` is separate from the existing `Error`: `Geometry(Error)`,
`BufferTooSmall { name: &'static str, needed: usize }`, or `Disconnected`.
The existing core error variants and other-language bindings have not changed.
Triangulation needs n-2 output triples and n scratch indices. Half-plane clipping reports its
exact output count before any writes. Convex clipping reports intermediate scratch needs and
final output needs. The final output buffer is written only on success for convex clipping.

## Input and boundary rules

Rings have at least three finite vertices and nonzero area, with either orientation.
Crossings, nonadjacent edge touches, consecutive collinear vertices and repeated closing points
are rejected. Predicates use exact comparisons of the computed float determinants, without a
fitted tolerance. Very near degeneracy may therefore fail in one float type and pass in another.
The retained half-plane is left of line_start -> line_end; the boundary is included.
Boundary-only contacts return an empty ring. Disconnected cuts are rejected because the return
buffer represents one ring. A convex clipping intermediate split is also rejected even if a
later cut would discard one component. A strictly convex clip accepts either orientation.

## Left out, with the reason

- Inward and outward mitred polygon offsets, including a caller miter limit, remain unimplemented.
  Detecting vanished or split inward offsets requires topology handling beyond intersecting shifted
  lines. This run completes and validates clipping and triangulation as whole functions within the
  writing budget; it does not expose an offset with incomplete split/vanish detection.
- Multiple output rings and clipping boundary degeneracies beyond an empty contact are left out:
  the current single-ring API reports `Disconnected` when its resulting boundary is not a strict
  simple ring. A future row can add a component-aware API without changing these signatures.
- Go and Ada now provide native ports of all three functions. WebAssembly and JavaScript wrap
  the core, and the Excel add-in exposes triangle and coordinate matrices. Offsets remain
  unavailable in all four interfaces because the core does not implement them.

## Validation

`tools/oracle/gen_polygon_tools.py --date 2026-12-22` generates the three Rust-only files in tests/data/polygon_tools/
from independent exact rational calculations and numpy values. It never invokes the crate.
Existing tests/fixtures files and their generator sources are unchanged.
Tests cover reference coordinates and counts, sum of triangle areas, cut area conservation,
orientation, translation, invalid inputs and buffer errors. Derivations are in the module docs;
no fitted constants occur in the geometry code. Citation: read: none, locator: missing.
