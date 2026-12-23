Plan: add polygon_clip_convex, polygon_clip_half_plane, polygon_offset, polygon_triangulate to Perl (FFI.pm) and R (dispatch.inc, archgeom.R, NAMESPACE).
Tests compare with tests/data/polygon_tools/*.tsv. Docs after code.
- explored perl FFI + R dispatch; no built lib yet.
- R done and tested (390 pass). Next: Perl FFI.pm make_tool, tests, docs.
- Perl FFI+docs+tests written (cannot run: no FFI::Platypus here). Docs done. Running gate next.
