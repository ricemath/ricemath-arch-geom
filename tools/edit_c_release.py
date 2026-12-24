# Copyright (c) 2026 Kevin J. Rice
"""One-time edit of .github/workflows/c-release.yml (levels, Windows on ARM64, replay)."""

p = ".github/workflows/c-release.yml"
with open(p) as fh:
    s = fh.read()


def row(t, o, sh, st, lv):
    return (
        f"          - target: {t}\n            os: {o}\n            shared: {sh}\n"
        f"            static: {st}\n            level: {lv}\n"
    )


rows = [
    ("x86_64-unknown-linux-gnu", "ubuntu-24.04", "so", "a"),
    ("aarch64-unknown-linux-gnu", "ubuntu-24.04-arm", "so", "a"),
    ("x86_64-apple-darwin", "macos-15-intel", "dylib", "a"),
    ("aarch64-apple-darwin", "macos-15", "dylib", "a"),
    ("x86_64-pc-windows-msvc", "windows-2025", "dll", "lib"),
    ("aarch64-pc-windows-msvc", "windows-11-arm", "dll", "lib"),
]
new = "        include:\n"
for r in rows:
    new += row(*r, "baseline")
for r in (rows[0], rows[4]):
    for lv in ("x86-64-v3", "x86-64-v4"):
        new += row(*r, lv)
old = s[s.index("        include:\n") : s.index("    runs-on: ${{ matrix.os }}")]
s = s.replace(old, new)


def sub(a, b):
    global s
    assert a in s, a
    s = s.replace(a, b, 1)


sub("      TARGET: ${{ matrix.target }}\n", "      TARGET: ${{ matrix.target }}\n      LEVEL: ${{ matrix.level }}\n")
sub(
    "      - name: Fetch locked dependencies",
    """      - name: Set the compiler flags of the processor level
        run: |
          if [[ "$LEVEL" != baseline ]]; then
            echo "RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma" >> "$GITHUB_ENV"
          fi
      - name: Fetch locked dependencies""",
)
sub(
    '          package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n',
    '          package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n'
    '          if [[ "$LEVEL" != baseline ]]; then package="${package}-${LEVEL}"; fi\n',
)
sub(
    "$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath",
    "$arch = if ($env:TARGET -like 'aarch64*') { 'arm64' } else { 'x64' }\n"
    "          $component = if ($arch -eq 'arm64') { 'Microsoft.VisualStudio.Component.VC.Tools.ARM64' } else { 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64' }\n"
    "          $vs = & $vswhere -latest -products '*' -requires $component -property installationPath",
)
sub("VsDevCmd.bat`\" -arch=x64 &&", "VsDevCmd.bat`\" -arch=$arch -host_arch=$arch &&")
replay = """      - name: Check the processor level of this runner
        id: cpu
        run: |
          rustc tests/c-archives/cpu.rs -o target/cpu
          if target/cpu "$LEVEL" > /dev/null; then
            echo "run=yes" >> "$GITHUB_OUTPUT"
          elif [[ "$LEVEL" == x86-64-v3 ]]; then
            echo "ERROR: the runner has no $LEVEL" >&2
            exit 1
          else
            echo "run=no" >> "$GITHUB_OUTPUT"
            mkdir -p notes
            echo "$TARGET $LEVEL: built and not run" > "notes/$TARGET-$LEVEL.txt"
          fi
      - uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v6
        if: steps.cpu.outputs.run == 'yes'
        with:
          python-version: '3.12'
      - name: Replay the fixture results with the library of the archive
        if: steps.cpu.outputs.run == 'yes'
        run: |
          python -m pip install pytest
          mkdir -p target/python python/pyrmatharchgeom/_lib
          # The results come from the baseline build, made without the level flags.
          env -u RUSTFLAGS cargo run --locked --quiet --release --target-dir target/host -p "$LIB_WASM_PACKAGE" --example "$LIB_REPLAY_EXAMPLE" > target/python/fixture_results.tsv
          cp "$PACKAGE/lib/$SHARED" python/pyrmatharchgeom/_lib/
          export PYTHONPATH="$PWD/python"
          export RICEMATH_ARCH_GEOM_LIB="$PWD/python/pyrmatharchgeom/_lib/$SHARED"
          export RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/python/fixture_results.tsv"
          python -c "import sys, pyrmatharchgeom as p; sys.exit(0 if p.NATIVE_PYO3 is None else 1)"
          python -m pytest -p no:cacheprovider python/tests/test_replay.py
          rm -rf python/pyrmatharchgeom/_lib
"""
sub("      - name: Pack with stable", replay + "      - name: Pack with stable")
sub(
    "LIB_CAPI_PACKAGE: ricemath-arch-geom-capi\n",
    "LIB_CAPI_PACKAGE: ricemath-arch-geom-capi\n  LIB_WASM_PACKAGE: ricemath-arch-geom-wasm\n  LIB_REPLAY_EXAMPLE: fixture_results\n",
)
sub(
    """          name: c-archive-${{ matrix.target }}
          path: dist/*
          if-no-files-found: error
""",
    """          name: c-archive-${{ matrix.target }}-${{ matrix.level }}
          path: dist/*
          if-no-files-found: error
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: c-note-${{ matrix.target }}-${{ matrix.level }}
          path: notes/*
          if-no-files-found: ignore
""",
)
sub(
    """          merge-multiple: true
          path: dist
""",
    """          merge-multiple: true
          path: dist
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: c-note-*
          merge-multiple: true
          path: notes
""",
)
sub(
    "x86_64-apple-darwin aarch64-apple-darwin x86_64-pc-windows-msvc; do",
    "x86_64-apple-darwin aarch64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc; do",
)
sub(
    """          archives=(*.tar.gz *.zip)
          test "${#archives[@]}" -eq 5""",
    """          for target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
            extension=tar.gz
            if [[ "$target" == *windows* ]]; then extension=zip; fi
            for level in x86-64-v3 x86-64-v4; do
              test -s "${LIB_CAPI_PACKAGE}-${version}-${target}-${level}.${extension}"
            done
          done
          archives=(*.tar.gz *.zip)
          test "${#archives[@]}" -eq 10""",
)
sub(
    """          gh release view "$GITHUB_REF_NAME" || gh release create "$GITHUB_REF_NAME" --verify-tag --title "$GITHUB_REF_NAME" --notes 'Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'""",
    """          text='Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'
          if compgen -G 'notes/*.txt' > /dev/null; then text="$text"$'\\n\\n'"$(cat notes/*.txt)"; fi
          gh release view "$GITHUB_REF_NAME" || gh release create "$GITHUB_REF_NAME" --verify-tag --title "$GITHUB_REF_NAME" --notes "$text\"""",
)
with open(p, "w") as fh:
    fh.write(s)
