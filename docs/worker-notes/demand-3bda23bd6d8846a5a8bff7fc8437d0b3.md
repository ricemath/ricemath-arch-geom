I will document the existing C API and add a small example whose output the gate checks.
I will keep changes to the six named task files and this required worker record.
I will verify the expected-output mismatch fails, restore the output, and run tools/gate.sh.
The launcher owns commits; verification results and timings will be recorded here.
Read the existing header and error implementation; wrote the C99 example and the three requested release-text additions.
- 2026-12-02T11:30:21Z launcher: no commit for 62 s; 122 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, capi/examples/example.c, docs/worker-notes/demand-3bda23bd6d8846a5a8bff7fc8437d0b3.md.
Drafted the API guide, including detail layout, units, all 24 named functions and link commands; added the final gate step.
Focused checks: empty expected block failed; changing 13 to 14 failed with diff; restored run matched both static and shared output. C lint v1 flags passed for the example.
Full tools/gate.sh exit 1; elapsed 12.52 seconds.
Full gate found clang-tidy requires braces around if bodies; added braces (example remains below 60 lines). Simulated no-cc branch printed the required skip and GATE GREEN.
Compared named core functions with the scope baseline: no signature, error or behavior change found; later added functions remain outside this documentation scope. Release-text diffs contain only the requested additions and PLAN removal.
Gate progress: C lint passed after braces; workspace tests, README examples, C replay and thread tests passed. Waiting for no_std, documentation and final C checks.
Full tools/gate.sh exit 0; elapsed 84.76 seconds.
Finished: tools/gate.sh exited 0 with final line GATE GREEN in 84.76 seconds, including the installed microcontroller target builds; no remaining task work.
For the launcher commit message: static/shared documented output passes; one changed expected number failed with diff and was restored; no-cc branch simulation passed; gate 84.76 seconds. No named core function changed signature, error or behavior from the scope baseline.
