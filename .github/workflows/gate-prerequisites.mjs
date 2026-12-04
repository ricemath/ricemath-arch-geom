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
  "c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go",
  "gofumpt", "goimports", "golangci-lint", "mh_lint", "mh_metric",
  "mkoctfile", "nm", "node", "octave", "perl", "perlcritic", "perltidy",
  "python3", "ruff", "rustup", "staticcheck", "tsc", "wine",
  "x86_64-w64-mingw32-gcc",
];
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
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:tools\/addin\.mjs|manifest\.xml) does not exist yet)/);
  }
  assert.doesNotMatch(gate, /^have(?:_go)?\(\)|\b(?:if|elif) have(?:_go)? |\bxll_ready\b|perl_tests_ready/m);
  const raceStep = gate.split('step "Go: tests with the race detector, benchmarks once"')[1]?.split("\nstep ")[0];
  assert.ok(raceStep);
  assert.match(raceStep, /CGO_ENABLED=1 go test -race/);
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

// Given the CI workflow, when inspected, then both events run setup, tests and the gate.
test("release workflow runs the provisioned gate on push and pull request", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  const uses = workflow.split("\n").filter((line) => /uses:/.test(line));
  assert.equal(uses.length, 3);
  for (const line of uses) assert.match(line, /uses: actions\/[\w-]+@[a-f0-9]{40} # v[\d.]+$/);
});
