Implement the authorized WebAssembly gate, native fixture output, and Node validation scripts.
Read repository rules and existing call/replay interfaces before writing the checks.
Verify intentional type and wasm argument failures, restore them, then run the project gate.
Record fixture counts, elapsed times, and any environment limits for the launcher commit.
Initial Node checks failed as expected without the built module; added both checks and native producer, including finite-overhang ordering and packed ring conversion. Next build and replay all rows.
First native run rejected an odd polygon coordinate; existing fixture closures discard the unmatched coordinate, so producer must mirror that packing. Clippy also requested borrowing the outcome, now corrected.
Focused checks pass: 2,034 fixture rows have equal bits; types check reports 3 value exports and 33 members. Native example passes expected error checks and clippy. Running required mutation probes with guaranteed source restoration, then full gate.
Type member removal failed as required (exit 1, 0.092 s); an initial probe harness assertion required correction, with source restored each time. Both simulated missing-tool gate branches printed SKIPPED and GATE GREEN. Running wasm-only argument swap and restoring before full gate.
Wasm-only argument swap probe failed as required (exit 1, 0.278 s); source restored. Full project gate is running. Final native format covers 14 fixture files and both precisions; no fixture or dependency changes.
