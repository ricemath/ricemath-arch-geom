# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/arch-geom@latest
```

For a fixed version, use `go get ricemath.com/arch-geom@v0.1.1`.

Import the package:

```go
import "ricemath.com/arch-geom"
```

## Check

```go
package main

import (
	"fmt"

	archgeom "ricemath.com/arch-geom"
)

func main() {
	angle, err := archgeom.PitchAngle(0.0, 1.0)
	fmt.Println(angle, err)
}
```

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads that from 1.25.

## Offline builds

Run `go mod vendor`. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom/go
go test ./...
```

The tests that need the files of the repository run only in a clone.

## Maintainers

The folder cgo holds the cgo package. It builds with the tag `ricemath_capi`. It needs the Rust static library.
