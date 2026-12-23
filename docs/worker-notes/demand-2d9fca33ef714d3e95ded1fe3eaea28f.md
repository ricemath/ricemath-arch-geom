Plan: fix the 3 clippy needless_borrow errors in capi (gate exit 101), then run fast checks.
Done: removed 3 needless borrows (capi/src/uncertain_abi.rs); replaced expect in capi/tests/uncertain_measured.rs. Clippy workspace clean, fmt clean, capi tests pass.
