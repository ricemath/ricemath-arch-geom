# @ricemath/arch-geom

Architectural geometry (pitches, stairs, ramps, arcs, volumes, polygons, shading) as a
WebAssembly module, in f64 and f32, for Node 22 and browsers. The JavaScript wrapper only
calls the module; the module does all computation.

## Install

```sh
npm install @ricemath/arch-geom
```

## Example (Node)

```js
import { load } from "@ricemath/arch-geom";

// With no argument, load() reads the arch-geom.wasm file of the package.
const m = await load();
console.log(m.version);
console.log(m.f64.rafterLength(4, 0.5));
// load(bytes) also accepts your own module bytes or a compiled WebAssembly.Module.
```

In a browser, `load()` fetches `arch-geom.wasm` next to `arch-geom.js`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-arch-geom-rust/blob/HEAD/docs/wasm.md)
for the module ABI, the error statuses and every function.

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
