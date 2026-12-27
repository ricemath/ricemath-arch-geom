Plan: fix the 3 MSRV-1.85 sites (stair_headroom.rs:783,786; uncertain/window_trace.rs:262), add RUSTUP_TOOLCHAIN=1.85.0 cargo check step to tools/gate.sh, check with cargo check if toolchain present.
Fixed 4 macro lines in capi/src/uncertain_abi.rs: _ const arg -> len of param array (1.85 rejects _ for const generic). Running msrv check.
Done: fixes, gate step (ran OK, 1.85 check exit 0), clippy lib clean, tests stair/validation_report/polygon_holes pass. Committing.
