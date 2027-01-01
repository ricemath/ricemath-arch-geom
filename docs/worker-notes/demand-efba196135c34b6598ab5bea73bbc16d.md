Plan: C forms _f32 exist already in capi; add generated _ratio/_i64 (tools/gen_capi_forms.py -> capi/src/forms.rs + header), then fix readers (tests/lists) for new names.
- 2027-01-01T13:49:18Z launcher: no commit for 82 s; 113 s elapsed. Files changed so far: CHANGELOG.d/last-functions-1.md, ada/README.md, ada/src/ricemath_arch_geom-whole_task.adb, ada/src/ricemath_arch_geom-whole_task.ads, ada/tests/expansion_tests.adb, cobol/README.md, cobol/test/replay.cob, cobol/test/replay.template, docs/ada.md, docs/excel-xll.md, docs/language-coverage.md, docs/pages/functions.md.
generator written, forms.rs + header generated; next: cargo test capi
committed generator+forms; next clippy, gate step, docs, reader fixes
kotlin/php/swift generators done+committed; running workspace tests to find other readers
- 2027-01-01T13:53:23Z launcher: no commit for 60 s; 358 s elapsed. Files changed so far: CHANGELOG.d/last-functions-1.md, ada/README.md, ada/src/ricemath_arch_geom-whole_task.adb, ada/src/ricemath_arch_geom-whole_task.ads, ada/tests/expansion_tests.adb, capi/examples/number_forms.c, capi/include/ricemath_archgeom.h, capi/src/forms.rs, capi/src/lib.rs, capi/tests/number_forms.rs, cobol/README.md, cobol/test/replay.cob.
docs + capi/README + example done; waiting ws tests /tmp/ws.txt, then fix readers
