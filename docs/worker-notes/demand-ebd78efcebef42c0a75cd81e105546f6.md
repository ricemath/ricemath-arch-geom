Plan: add C exports for polygon_triangulate/clip_half_plane/clip_convex (f64,f32), then Java; commit per language. Offset does not exist in Rust (see x50 note), so not covered.
C exports done (capi/src/lib.rs, header regenerated). Next: capi test vs tests/data, then Java.
C test capi/tests/polygon_tools.rs passes (7 tests). Next: Java (header-comparison test) so the gate stays green.
