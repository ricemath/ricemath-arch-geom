Plan: 9 Rust functions (winder_tread, flight_clear_height, winder_clear_height, headroom_opening_start, stair_landings, rafter_cuts, hip_roof_framing, overhang_fins_shade, window_grid_shade).
Order: C exports + header (gen_capi.py) first, then Java, then other languages one by one; commit after each.
Turn budget is small (30), so later languages may stay for a continuation task.
- 2026-12-22T23:24:01Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/include/ricemath_archgeom.h, capi/src/lib.rs, docs/worker-notes/demand-cf588aeecd2f4d49a29a0a4e6d593dca.md.
