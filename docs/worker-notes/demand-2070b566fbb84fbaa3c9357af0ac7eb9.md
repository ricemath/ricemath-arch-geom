Port the shade module to the existing generic Ada library.
Read the Rust definitions, tests, fixtures, and existing Ada replay design first.
Write failing Ada tests before the implementation and preserve Rust checks and operation order.
Run focused Ada validation and the configured full gate; keep changes within the row limit.
Read the existing helpers and replay harness; shade also contains finite_overhang_shade, so include it and its Rust tests.
The new AUnit registration failed to compile because the shade package was absent, as expected. Implemented all five functions with shared range checks and the existing result types; next compile and replay.
