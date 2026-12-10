# Contributing

The Go code is a port. The behaviour comes from the Rust crate and spec/ of this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- For everything, run `tools/gate.sh` in the repository root.

## Format and lint

The gate runs gofumpt, goimports, go vet, staticcheck and golangci-lint. The lint settings are in .golangci.yml.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks that they are equal.

## Problems

Report problems at https://github.com/ricemath/ricemath-arch-geom/issues.
