# Release 0.1.0: owner checklist

Release 0.1.0 is prepared but not published. The release preparation keeps `publish = false`;
it runs no publish command and creates no tag. The owner performs the first publish.

## First publish (owner only)

1. Review the open points and owner decisions below, then remove `publish = false` from `Cargo.toml`.
2. Run `nice -n 10 tools/gate.sh`; require exit status 0 and final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` from the clean release checkout and review its files.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish` for the first publication of version 0.1.0.
6. Tag the published release `v0.1.0`.

## Open points from PLAN.md

- The float mirror uses the host C math library while the crate uses `libm`; the fixture factor 4
  covers that difference. A separate platform matrix remains later work.
- No comparison with worked examples from books has been made; no such source was read.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but has no toolchain build.
- No CI workflow is present; adding one is an owner step.
- Speed has not been measured.

The seed's missing implementations and row tests are complete, including the committed validation
report. The remaining open points above are not claims of completed validation.

## Owner decisions: seven adjustments to STRUCT-9

1. Owner gate D13: no limit, factor or table of a building code (riser and tread limits, ramp slopes,
   headroom, guard heights) is in the crate, its docs, its specs or its fixtures. The checks compare with
   limits that the caller gives; the fixture limits are arbitrary test numbers, not code values.
2. Stairs: straight flights with equal risers (the count is the ceiling of the total rise over the largest
   riser). Winders, spiral stairs, headroom and landings of stairs are later.
3. Ramps: equal runs at the largest slope with level landings between them. Cross slopes and curved ramps
   are later.
4. Polygon takeoffs: simple polygons (no self-crossing; not checked), either orientation; area, perimeter,
   centroid and the volume between the polygon and a sloped plane. Holes, offsets (wall thickness),
   clipping and triangulation are later.
5. Roofs: the hip or valley of two planes over a right-angle corner, the area of a roof plane, the gable
   end area. Corners at other plan angles, the backing and side cuts of rafters and roof framing lists are
   later.
6. Sun shading: the shadow angles from a sun position of the caller, an infinitely long overhang and an
   infinitely tall fin. Finite overhangs, combined overhangs and fins and shaded areas of window grids are
   later. Solar position is the job of `ricemath-solar` (BUILD-4).
7. Circular arcs (arches, curved walls, bay windows): added from the plan word "general geometry"; the
   segment area uses a series below an angle of 1 because `angle - sin(angle)` cancels.


## Package file inventory

The following is the output of `cargo package --offline --locked --list --allow-dirty`
with publication still disabled. Both `tests/fixtures/` and `tools/` are included in the package.
Cargo also lists generated metadata (`.cargo_vcs_info.json` and `Cargo.toml.orig`). The owner should
review the final clean-checkout list again before publishing.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-00e9c2d25bf44cb481222ac2438eb91d.md`
- `rust-toolchain.toml`
- `spec/arc.yaml`
- `spec/pitch.yaml`
- `spec/polygon.yaml`
- `spec/ramp.yaml`
- `spec/roof.yaml`
- `spec/shade.yaml`
- `spec/stair.yaml`
- `spec/volume.yaml`
- `src/arc.rs`
- `src/error.rs`
- `src/float.rs`
- `src/lib.rs`
- `src/pitch.rs`
- `src/polygon.rs`
- `src/ramp.rs`
- `src/roof.rs`
- `src/shade.rs`
- `src/stair.rs`
- `src/volume.rs`
- `tests/arc.rs`
- `tests/common/mod.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/pitch.rs`
- `tests/polygon.rs`
- `tests/ramp.rs`
- `tests/replay_guard.rs`
- `tests/roof.rs`
- `tests/shade.rs`
- `tests/stair.rs`
- `tests/validation_report.rs`
- `tests/volume.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

## crates.io package

The `include` key of `Cargo.toml` sets the files of the crate. The gate step
`crates.io package: file list and size` checks the list and the size. Its output line on this
repository:

    crates.io package: 90 files, archive 191577 bytes

Extra paths of the `include` list (outside `src/`, `tests/`, `examples/` and the release files), and the
test that reads each one:

- `PLAN.md`: `tests/sverif.rs` (`documented_scope_and_provenance_agree`), and a link of `README.md`
  (`tests/doc_examples.rs`, `readme_and_guide_links_resolve`).
- `docs/guide/` (folder): `tests/doc_examples.rs` (`guide_index_covers_readme_task_groups`,
  `readme_and_guide_links_resolve`).
- `docs/validation-report.json`: `tests/validation_report.rs` (`validation_report_matches_committed_output`).
- `docs/c-api.md`, `docs/excel-xll.md`, `docs/excel.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`,
  `docs/python.md`, `docs/release-checklist-0.1.md`, `docs/wasm.md`, `spec/arc.yaml`, `spec/roof.yaml`,
  `spec/shade.yaml`, `spec/volume.yaml`: link targets of `README.md` and `docs/guide/*.md`, checked by
  `tests/doc_examples.rs` (`readme_and_guide_links_resolve`).
- `tools/oracle/gen_grid_volume.py`: `tests/sverif.rs` (`documented_scope_and_provenance_agree`).
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs` (`public_function_docs_and_rejection_cases_pass`).

Trusted publishing (owner steps, after the first publish by hand):

1. crates.io, crate settings of `ricemath-arch-geom`, Trusted Publishing: add a GitHub publisher with
   repository `ricemath/ricemath-arch-geom-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: make the environment `crates-io` with required reviewers.
3. Remove `publish = false` from `Cargo.toml` before the first publish. Push a tag `v<version>`; the
   workflow `.github/workflows/release.yml` publishes only a version that is not on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s``
- `cargo test --offline` in a copy of `package/ricemath-arch-geom-0.1.0/` outside the repository,
  last line: `` `--test lint_standard` `` (the command fails). 25 test targets pass. One test fails:
  `tests/lint_standard.rs` (`lint_standard_and_direct_and_conditional_rejection_cases_pass`). It runs
  `tools/lint/check_lints.py` on the repository tree. Cargo rewrites `Cargo.toml` in the package (no
  `[workspace.lints.*]` tables, own `[lints.*]` tables), and `.cargo/config.toml` is not in the package.
  No addition to the `include` list makes this test pass. It is an open point for the owner (see
  `NEEDS_OWNER.json` of this task).
