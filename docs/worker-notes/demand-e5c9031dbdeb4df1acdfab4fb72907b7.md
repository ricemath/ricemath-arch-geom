Plan: for the 11 missed mutants in float.rs, shade.rs, polygon.rs, kill those a test can see; list the rest as equivalent.
First reading: all 11 look equivalent (disjoint bits, unreachable equality, equal results). Verify with code and a run, then pin the boundaries with tests.
Wrote doc and half-turn tests; same 11 sites as docs/mutants/4-6, all equivalent. Next: tests, mutants run, gate.
- 2026-12-08T21:11:23Z launcher: no commit for 61 s; 151 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:12:25Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:13:27Z launcher: no commit for 61 s; 276 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:14:38Z launcher: no commit for 65 s; 346 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:15:42Z launcher: no commit for 60 s; 410 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:16:45Z launcher: no commit for 60 s; 473 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:17:47Z launcher: no commit for 61 s; 535 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:18:49Z launcher: no commit for 61 s; 597 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:19:52Z launcher: no commit for 60 s; 660 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
First mutants run cut off at 590 s with 9 MISSED, all in the doc; rerunning in background, then gate.
- 2026-12-08T21:21:25Z launcher: no commit for 61 s; 754 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:22:28Z launcher: no commit for 60 s; 816 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:23:33Z launcher: no commit for 61 s; 882 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:24:37Z launcher: no commit for 60 s; 945 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:25:40Z launcher: no commit for 60 s; 1008 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:26:42Z launcher: no commit for 61 s; 1071 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:27:44Z launcher: no commit for 60 s; 1132 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:28:48Z launcher: no commit for 60 s; 1196 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:29:53Z launcher: no commit for 64 s; 1261 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
Gate cut at 590 s (reached WebAssembly step, no failure seen); rerunning in background.
- 2026-12-08T21:31:24Z launcher: no commit for 60 s; 1352 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:32:27Z launcher: no commit for 60 s; 1415 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
Full mutants run: 388 tested, 11 missed (exactly the 11 listed), 334 caught, 43 unviable, no timeout. Waiting on gate (background).
- 2026-12-08T21:34:02Z launcher: no commit for 60 s; 1510 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:35:04Z launcher: no commit for 60 s; 1572 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:36:07Z launcher: no commit for 60 s; 1636 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
- 2026-12-08T21:37:12Z launcher: no commit for 60 s; 1700 s elapsed. Files changed so far: docs/mutants/7-float-shade.md, docs/worker-notes/demand-e5c9031dbdeb4df1acdfab4fb72907b7.md, tests/mutants_7_float_shade.rs.
Done: tools/gate.sh exit 0, GATE GREEN. 0 killed, 11 equivalent; no src/ change. Nothing remains.
