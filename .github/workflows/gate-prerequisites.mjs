import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = [
  "c++", "cargo", "cc", "clang-tidy", "cppcheck", "dotnet", "g++", "gcc", "go",
  "gofumpt", "goimports", "golangci-lint", "java", "javac", "javadoc", "mh_lint", "mh_metric",
  "mkoctfile", "nm", "node", "octave", "perl", "perlcritic", "perltidy",
  "python3", "ruff", "rustup", "staticcheck", "tsc", "wine",
  "x86_64-w64-mingw32-gcc",
];
// Given the setup script, when it is read, then it installs no tool: the tools come from the shared gate image.
const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
const toolInstallers = [
  /\bapt(?:-get)?\s/, /\bsudo\b/, /\bnpm\s+(?:install|i)\b/, /\bpip3?\s+install\b/, /\bpython3\s+-m\s+pip\b/,
  /\bgo\s+install\b/, /\brustup\s+(?:toolchain|target|component)\s+(?:install|add)\b/, /\brustup\s+target\s+add\b/,
];
test("gate-setup.sh installs no tool", () => {
  for (const line of setup.split("\n").filter((line) => !line.trim().startsWith("#"))) {
    for (const installer of toolInstallers) assert.doesNotMatch(line, installer, `gate-setup.sh must not install tools: ${line}`);
  }
});
test("the setup fetches every Cargo.lock of the repository", () => {
  const ls = spawnSync("git", ["ls-files", "*Cargo.lock"], { cwd: root, encoding: "utf8" });
  assert.ok(ls.stdout.includes("python/pyo3/Cargo.lock"));
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path/);
});
// ARM64 tools are optional; their absence skips only the NEON step.
const optionalTools = ["qemu-aarch64", "aarch64-linux-gnu-gcc"];
const arm64Skip = "SKIPPED: ARM64 NEON (requires aarch64 Rust target, qemu-aarch64 and aarch64-linux-gnu-gcc)";
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

test("the toolchain declares every target required by the gate", () => {
  const toolchain = readFileSync(join(root, "rust-toolchain.toml"), "utf8");
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(declared, "rust-toolchain.toml must provision the gate targets");
  const names = [...declared[1].matchAll(/"([^"]+)"/g)].map((match) => match[1]);
  const required = gate.match(/^for target in ([^;]+); do$/m);
  assert.ok(required, "gate declares its required targets");
  for (const target of required[1].trim().split(/\s+/)) {
    assert.ok(names.includes(target), `rust-toolchain.toml must provision ${target}`);
  }
});

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), "archgeom-gate-"));
  try {
    return run(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function prerequisiteFailure({ missingTool, missingTarget, rustupFails, missingModule, missingComponent }) {
  sandbox((dir) => {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, "tools"));
    copyFileSync(join(root, "tools/gate.sh"), join(dir, "tools/gate.sh"));
    copyFileSync("/usr/bin/dirname", join(bin, "dirname"));
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = "exit 0\n";
      if (tool === "cargo") {
        body = `if [[ "$2" == --version ]]; then\n  [[ "$1" != "${missingComponent ?? "none"}" ]]\n  exit $?\nfi\necho "unexpected cargo invocation" >&2\nexit 73\n`;
      } else if (tool === "rustup") {
        body = rustupFails ? "exit 9\n" : `printf "%s\\n" ${targets.filter((target) => target !== missingTarget).join(" ")}\n`;
      } else if (tool === "perl" && missingModule?.startsWith("Perl")) {
        body = `[[ "$1" != "-M${missingModule.slice(5)}" ]]\n`;
      } else if (tool === "python3" && missingModule === "Python pytest") {
        body = "exit 1\n";
      }
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}`);
      chmodSync(path, 0o755);
    }
    const result = spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: dir,
      env: { HOME: dir, PATH: bin },
      encoding: "utf8",
      timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    const message = missingTool ? `required tool ${missingTool} is not installed`
      : missingTarget ? `required Rust target ${missingTarget} is not installed (rustup target add ${missingTarget})`
      : rustupFails ? "cannot list installed Rust targets"
      : missingModule ? `required ${missingModule.startsWith("Perl") ? "Perl" : "Python"} module ${missingModule.split(" ")[1]} is missing`
      : `required Rust component ${missingComponent === "fmt" ? "rustfmt" : "clippy"} is not installed`;
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  });
}

for (const missingTool of tools) {
  test(`missing tool ${missingTool} fails before cargo`, () => prerequisiteFailure({ missingTool }));
}
for (const missingTarget of targets) {
  test(`missing target ${missingTarget} fails before cargo`, () => prerequisiteFailure({ missingTarget }));
}
test("rustup failure is reported", () => prerequisiteFailure({ rustupFails: true }));
for (const missingModule of ["Perl FFI::Platypus", "Perl Test2::V0", "Python pytest"]) {
  test(`missing ${missingModule} is reported`, () => prerequisiteFailure({ missingModule }));
}
for (const missingComponent of ["fmt", "clippy"]) {
  test(`missing cargo ${missingComponent} is reported`, () => prerequisiteFailure({ missingComponent }));
}

for (const [name, workflow, status] of [
  ["absent workflow folder", null, 0],
  ["empty workflow folder", "", 0],
  ["unpinned action", "steps:\n  - uses: actions/checkout@v4\n", 1],
  ["pinned action", `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`, 0],
  ["missing tag comment", `steps:\n  - uses: actions/checkout@${"a".repeat(40)}\n`, 1],
  ["short hash", `steps:\n  - uses: actions/checkout@${"a".repeat(39)} # v4\n`, 1],
  ["nested action path", `steps:\n  - uses: owner/repo/path@${"B".repeat(40)} # v1\n`, 0],
]) {
  test(`workflow pin check: ${name}`, () => sandbox((dir) => {
    if (workflow !== null) {
      mkdirSync(join(dir, ".github/workflows"), { recursive: true });
      if (workflow) writeFileSync(join(dir, ".github/workflows/ci.yml"), workflow);
    }
    const source = gate.match(/node --input-type=module <<\x27JS_WORKFLOW\x27\n([\s\S]*?)\nJS_WORKFLOW/);
    assert.ok(source, "gate contains the workflow pin check");
    const result = spawnSync(process.execPath, ["--input-type=module", "-e", source[1]], {
      cwd: dir, encoding: "utf8", timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status) assert.match(result.stderr, /gate: ERROR:.*ci.yml:2/);
  }));
}

test("only repository file guards can skip checks", () => {
  for (const line of gate.split("\n").filter((line) => line.includes("SKIPPED:"))) {
    if (line.trim() === `echo "${arm64Skip}"`) continue;
    assert.match(line, /SKIPPED: (?:gnatformat|gnatcheck|gnatprove|no C files|no JavaScript files|excel\/(?:tools\/addin\.mjs|manifest\.xml) does not exist yet)/);
  }
  assert.doesNotMatch(gate, /SKIPPED: (?:gprbuild|AUnit|aunit)/);
  assert.match(gate, /fail "Ada AUnit tests need gprbuild, which is missing"/);
  assert.match(gate, /fail "Ada AUnit tests need AUnit \(aunit\.gpr\), which is missing"/);
  assert.match(gate, /GPR_PROJECT_PATH=.*\/usr\/share\/gpr:\/usr\/local\/share\/gpr:\$HOME\/\.local\/share\/gpr/);
  assert.doesNotMatch(gate, /^have(?:_go)?\(\)|\b(?:if|elif) have(?:_go)? |\bxll_ready\b|perl_tests_ready/m);
  const raceStep = gate.split('step "Go: tests with the race detector, benchmarks once"')[1]?.split("\nstep ")[0];
  assert.ok(raceStep);
  assert.match(raceStep, /CGO_ENABLED=1 go test -tags ricemath_capi -race/);
  assert.doesNotMatch(raceStep, /CGO_ENABLED=0/);
  assert.match(gate, /require_tool eslint/);
  assert.match(gate, /require_tool prettier/);
  assert.match(gate, /fail "required JavaScript package @types\/node is not installed"/);
  assert.match(gate, /fail "required JavaScript package typescript-eslint is not installed"/);
});

test("XLL replay includes the aggregate flag for successful check results", () => sandbox((dir) => {
  const source = gate.match(/node --input-type=module - target\/xll\/fixture_results.tsv <<\x27JS_XLL_RESULTS\x27\n([\s\S]*?)\nJS_XLL_RESULTS/);
  assert.ok(source, "gate adapts the native result shape to the XLL result shape");
  const zero = "0000000000000000";
  const one = "3ff0000000000000";
  const record = (id, values, status = 0, precision = "f64") =>
    `R\t${precision}\t${id}\tsynthetic\t-\t${values}\t${status}\t-`;
  const unchanged = [record(15, "-", 1), record(17, `${one},${zero}`, 0, "f32"), record(3, one), "END 8"];
  const input = [
    record(15, `${one},${one},${one}`), record(15, `${one},${zero},${one}`),
    record(17, `${one},${one}`), record(17, `${zero},${one}`), ...unchanged,
  ].join("\n") + "\n";
  const path = join(dir, "results.tsv");
  writeFileSync(path, input);
  const result = spawnSync(process.execPath, ["--input-type=module", "-", path], {
    input: source[1], encoding: "utf8", timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(readFileSync(path, "utf8"), [
    record(15, `${one},${one},${one},${one}`), record(15, `${one},${zero},${one},${zero}`),
    record(17, `${one},${one},${one}`), record(17, `${zero},${one},${zero}`), ...unchanged,
  ].join("\n") + "\n");
}));

for (const [name, values] of [
  ["missing individual flag", "3ff0000000000000"],
  ["non-boolean individual flag", "3ff0000000000000,4000000000000000"],
]) {
  test(`XLL replay rejects ${name}`, () => sandbox((dir) => {
    const source = gate.match(/node --input-type=module - target\/xll\/fixture_results.tsv <<\x27JS_XLL_RESULTS\x27\n([\s\S]*?)\nJS_XLL_RESULTS/);
    assert.ok(source);
    const path = join(dir, "results.tsv");
    const input = `R\tf64\t17\tsynthetic\t-\t${values}\t0\t-\nEND 1\n`;
    writeFileSync(path, input);
    const result = spawnSync(process.execPath, ["--input-type=module", "-", path], {
      input: source[1], encoding: "utf8", timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /unexpected native stair\/ramp check result shape/);
    assert.equal(readFileSync(path, "utf8"), input);
  }));
}

// Given release metadata, when the gate validates it, then only blank owner fields pass.
for (const [name, mutate, status] of [
  ["real files", () => {}, 0],
  ["Zenodo DOI", (files) => { files.zenodo.doi = "filled"; }, 1],
  ["citation DOI", (files) => { files.citation += '\ndoi: "filled"\n'; }, 1],
  ["Zenodo publication date", (files) => { files.zenodo.publication_date = "filled"; }, 1],
  ["creator ORCID", (files) => { files.zenodo.creators[0].orcid = "filled"; }, 1],
  ["citation ORCID", (files) => { files.citation += '\n    orcid: "filled"\n'; }, 1],
  ["citation release date", (files) => { files.citation += '\ndate-released: "filled"\n'; }, 1],
  ["different titles", (files) => { files.zenodo.title = "different"; }, 1],
  ["wrong license", (files) => { files.zenodo.license = "different"; }, 1],
  ["wrong CFF version", (files) => { files.citation = files.citation.replace("1.2.0", "1.1.0"); }, 1],
  ["explicit blank citation fields", (files) => { files.citation += '\norcid: ""\ndoi: ""\ndate-released: ""\n'; }, 0],
  ["invalid JSON", (files) => { files.json = "{"; }, 1],
]) {
  test(`release files: ${name}`, () => sandbox((dir) => {
    const source = gate.match(/python3 -I - <<\x27PY_RELEASE\x27\n([\s\S]*?)\nPY_RELEASE/);
    assert.ok(source, "gate contains the release metadata check");
    const files = {
      citation: readFileSync(join(root, "CITATION.cff"), "utf8"),
      zenodo: JSON.parse(readFileSync(join(root, ".zenodo.json"), "utf8")),
    };
    mutate(files);
    writeFileSync(join(dir, "CITATION.cff"), files.citation);
    writeFileSync(join(dir, ".zenodo.json"), files.json ?? JSON.stringify(files.zenodo));
    const result = spawnSync("python3", ["-I", "-"], {
      cwd: dir, input: source[1], encoding: "utf8", timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status) assert.match(result.stderr, /gate: ERROR: release files:/);
  }));
}

// Given a cargo package file list, when the gate checks it, then only crate files pass.
const packageList = (() => {
  const run = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
    cwd: root, encoding: "utf8", timeout: 50000,
    env: { ...process.env, PATH: `${process.env.HOME}/.cargo/bin:${process.env.PATH}` },
  });
  assert.ifError(run.error);
  assert.equal(run.status, 0, run.stderr);
  return run.stdout;
})();
for (const [name, list, exit, message] of [
  ["list of this repository", packageList, 0, null],
  ["extra path tools/gate.sh", `${packageList}tools/gate.sh\n`, 0, /path tools\/gate\.sh is not allowed/],
  ["missing LICENSE-MIT", packageList.replace(/^LICENSE-MIT\n/m, ""), 0, /required path LICENSE-MIT/],
  ["failing cargo", packageList, 1, /cargo package --list failed with exit 1/],
]) {
  test(`crates.io package: ${name}`, () => sandbox((dir) => {
    const source = gate.match(/python3 -I - <<\x27PY_PACKAGE\x27\n([\s\S]*?)\nPY_PACKAGE/);
    assert.ok(source, "gate contains the crates.io package check");
    const bin = join(dir, "bin");
    mkdirSync(bin);
    writeFileSync(join(dir, "list.txt"), list);
    writeFileSync(join(bin, "cargo"), `#!/bin/bash\ncat "${join(dir, "list.txt")}"\nexit ${exit}\n`);
    chmodSync(join(bin, "cargo"), 0o755);
    const result = spawnSync("python3", ["-I", "-"], {
      cwd: dir, input: source[1], encoding: "utf8", timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
    assert.ifError(result.error);
    if (message) {
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, /gate: ERROR: crates\.io package:/);
      assert.match(result.stderr, message);
    } else {
      assert.equal(result.status, 0, result.stdout + result.stderr);
      assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
    }
  }));
}

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.doesNotMatch(workflow, /crates-io-auth-action@(?!3268eb413133e2960fa4ae0e963ca76380c54cd9)/);
  assert.doesNotMatch(workflow, /tools\/gate\.sh/);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  assert.equal(workflow.match(/id-token: write/g)?.length, 1);
  const [top, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, "workflow has the job publish-crate");
  assert.doesNotMatch(top, /id-token/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n/m);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(workflow, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-arch-geom$/m);
  assert.match(publish, /- run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  for (const line of workflow.split("\n").filter((line) => /uses:/.test(line))) {
    assert.match(line, /uses: [\w./-]+@[a-f0-9]{40} # (?:v[\d.]+|stable)$/);
  }
}

// Given the release workflow, when inspected, then a v tag publishes through trusted publishing and a manual start runs the check only.
test("release workflow publishes on a v tag with trusted publishing", () => {
  checkReleaseWorkflow(readFileSync(join(root, ".github/workflows/release.yml"), "utf8"));
});

// Given a workflow with a stored token, id-token in the check job, or no environment, when checked, then the check fails.
for (const [name, mutate] of [
  ["a stored token", (text) => text.replace("    environment: crates-io\n", () => "    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n")],
  ["id-token in the check job", (text) => text.replace("      id-token: write\n", () => "").replace("  check:\n    runs-on: ubuntu-24.04\n", () => "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n")],
  ["no environment", (text) => text.replace("    environment: crates-io\n", () => "")],
]) {
  test(`release workflow check rejects ${name}`, () => {
    const workflow = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
    const mutated = mutate(workflow);
    assert.notEqual(mutated, workflow);
    assert.throws(() => checkReleaseWorkflow(mutated));
  });
}

// Given the CI workflow, when inspected, then the gate job runs in the shared image and the steps run in order.
const ciWorkflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
test("ci workflow keeps its name, triggers and permissions", () => {
  assert.match(ciWorkflow, /^name: gate$/m);
  assert.match(ciWorkflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
  assert.match(ciWorkflow, /^permissions:\n  contents: read$/m);
  assert.match(ciWorkflow, /^  gate:$/m);
  assert.match(ciWorkflow, /runs-on: ubuntu-24\.04/);
});
// Given the gate job, when inspected, then it uses the image by its sha256 digest.
test("gate job uses the shared image by its sha256 digest", () => {
  assert.match(ciWorkflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
  assert.match(ciWorkflow, /^      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m);
  assert.doesNotMatch(ciWorkflow, /ricemath-gate:(?!\S*@sha256)/);
});
// Given the gate job, when inspected, then the checkout is full and git trusts the workspace.
test("gate checkout has fetch-depth 0 and the safe.directory line", () => {
  assert.match(ciWorkflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(ciWorkflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
});
// Given the gate job, when inspected, then the steps run setup, the prerequisite test and the gate in order.
test("gate job runs setup, prerequisites and the gate in order", () => {
  assert.match(ciWorkflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  assert.doesNotMatch(ciWorkflow, /rustup toolchain install|dtolnay\/rust-toolchain|setup-node|setup-go|apt-get/);
  const uses = ciWorkflow.split("\n").filter((line) => /uses:/.test(line));
  assert.equal(uses.length, 1);
  for (const line of uses) assert.match(line, /uses: actions\/[\w-]+@[a-f0-9]{40} # v[\d.]+$/);
});

// Given absent ARM64 tools, when the optional step runs, then one exact skip line is printed.
for (const missing of [...optionalTools, "aarch64-unknown-linux-gnu"]) {
  test(`ARM64 step skips once without ${missing}`, () => sandbox((dir) => {
    const source = gate.split('step "ARM64 NEON: clippy and batch tests"\n')[1]?.split("\nstep ")[0];
    assert.ok(source);
    for (const tool of optionalTools) {
      assert.ok(!tools.includes(tool));
      if (tool === missing) continue;
      const path = join(dir, tool);
      writeFileSync(path, "#!/bin/bash\nexit 0\n");
      chmodSync(path, 0o755);
    }
    const rustup = join(dir, "rustup");
    writeFileSync(rustup, `#!/bin/bash\necho ${missing === "aarch64-unknown-linux-gnu" ? "" : "aarch64-unknown-linux-gnu"}\n`);
    chmodSync(rustup, 0o755);
    const result = spawnSync("/bin/bash", ["-c", `${source}\necho 'GATE GREEN'`], {
      env: { PATH: dir }, encoding: "utf8", timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout, `${arm64Skip}\nGATE GREEN\n`);
    assert.equal(result.stderr, "");
  }));
}
