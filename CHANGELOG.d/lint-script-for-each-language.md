## Lint script for each language (unreleased)

- tools/lint.sh lints the languages other than Rust and Python before the end of the writing; with no argument it takes only the languages that the branch changed. The gate runs `sh tools/lint.sh --all`. A missing tool is an error. tools/lint/lint_self_test.sh tests it.
