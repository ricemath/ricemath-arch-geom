# Assistant function descriptions

`functions.json` describes the 43 plain public functions exported by
`pyrmatharchgeom.__all__`. Numeric forms belong to their base function's `forms`
list. Imported implementation helpers are outside that public API.

The summaries and units follow `docs/pages/functions.md`, `README.md`, the module
specifications in `spec/`, and the method sections named by
`docs/bibliography/functions.toml`. All these functions have repository
derivations; no new external source was read. Spreadsheet names come from
`excel/generated/functions.json` and use the `ARCHGEOM` namespace.

`L` means one length unit chosen by the caller; `L²` and `L³` are its square and
cube. Angles are in radians. `1` means a pure number, including ratios, counts,
enumeration values and Boolean flags. The grid input has both length fields and
count fields, described individually in its meaning. Output names are Python
record fields; the framing call returns a list of records. `whole_task` means
one call answers the quantity question; conversion factors and sun-angle
preparation are marked false.

The examples use arbitrary caller limits, with no building-code limits. Their
results are produced by the package, including records as JSON objects. Each
function occupies one line to keep both catalog copies within the task's
added-line budget.

From the repository root, with the compiled C library available in the usual
Python binding environment:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmatharchgeom --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmatharchgeom --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmatharchgeom
```

`--write` refreshes example results and the package copy. Review those results
against the function documentation before accepting changes. The normal check
compares both files, executes every example, checks complete public-function
coverage, and tests all 43 plain-language questions in `questions.tsv`. Each
question must find its target in the first three results. Improve the summary
or aliases when retrieval fails.

`python/tests/test_assistant.py` reads the catalog using `importlib.resources`
and compares its bytes with the documentation. `tools/gate.d/65-assistant.sh`
runs this test against the installed wheel as well as checking the catalog and
checker self-tests. The wheel includes the catalog as package data.
