"""Generate route O, X and float-mirror data for curved ramp slopes."""
from __future__ import annotations

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"

def main() -> None:
    """Generate both dtype fixtures from independent formulas and mirrors."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        eps = float(np.finfo(dtype).eps)
        cases = [(float(dtype(r)), float(dtype(t)), float(dtype(c)), float(dtype(w)))
                 for r, t, c, w in [(1, 1.2, 3, 2), (2, 3.14, 5, 4), (0.1, 0.5, 1, .4),
                                    (10, 6.2, 20, 10), (3, .01, 2, 1)]]
        for j, args in enumerate(cases):
            rise, turn, radius, width = map(mp.mpf, args)
            ri, ro = radius-width/2, radius+width/2
            oracle = [rise/(ri*turn), rise/(radius*turn), rise/(ro*turn),
                      mp.hypot(radius*turn, rise)]
            rr, tt, cc, ww = map(dtype, args)
            mirror = [dtype(rr/(dtype(cc-ww*dtype(.5))*tt)), dtype(rr/(cc*tt)),
                      dtype(rr/(dtype(cc+ww*dtype(.5))*tt)), np.hypot(dtype(cc*tt), rr)]
            chord = 10000
            xinner, xcentre, xouter = [float(args[0]/(r*args[1])) for r in
                                       (args[2]-args[3]/2, args[2], args[2]+args[3]/2)]
            xc = sum(math.hypot(args[2]*args[1]/chord,
                                args[0]/chord) for _ in range(chord))
            xs = [xinner, xcentre, xouter, xc]
            for i, (o, y, x) in enumerate(zip(oracle, mirror, xs, strict=True)):
                scale = abs(float(o)) or 1.0
                err = abs(float(y)-float(o))/(eps*scale)
                k = 2**math.ceil(math.log2(max(16, 4*err)))
                rows.append([
                    "curved_ramp_slopes", "-", f"c{j}",
                    ",".join(map(repr, args)), i, "-", repr(float(o)),
                    repr(scale), repr(k), repr(x),
                ])
        errors = [
            ((0, 1, 1, 1), "InvalidInput:rise"),
            ((1, 0, 1, 1), "InvalidInput:turn"),
            ((1, 1, 0, 1), "InvalidInput:centre_radius"),
            ((1, 1, 1, 0), "InvalidInput:width"),
            ((1, 1, 1, 2), "InvalidInput:width"),
        ]
        for j, (args, error) in enumerate(errors):
            rows.append([
                "curved_ramp_slopes", "-", f"e{j}", ",".join(map(str, args)),
                0, error, "-", "-", "-", "-",
            ])
        # Resultant rows use the same schema with their own function name.
        for j, (raw_a, raw_b) in enumerate([(0.3, 0.4), (-2, 1), (1e-4, 3)]):
            a, b = float(dtype(raw_a)), float(dtype(raw_b))
            o = mp.hypot(mp.mpf(a), mp.mpf(b))
            y = float(np.hypot(dtype(a), dtype(b)))
            scale, k = abs(float(o)) or 1.0, 16.0
            rows.append([
                "resultant_slope", "-", f"r{j}", f"{a!r},{b!r}", 0, "-",
                repr(float(o)), repr(scale), repr(k), repr(math.hypot(a, b)),
            ])
        header = (
            f"# generator: tools/oracle/gen_curved_ramp.py 1.0; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}; "
            f"precision: 60 digits; inputs rounded to {dtype.__name__}; "
            "X arc length: 10000 chords; resultant X: sampled directional slopes; "
            "O bound: k*eps*scale; scale=|o| (1 for zero)."
        )
        path = ROOT / "tests" / "data" / f"curved_ramp{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        table = "\n".join("\t".join(map(str, row)) for row in rows)
        content = f"{header}\n{COLUMNS}\n{table}\n"
        path.write_text(content, encoding="utf-8")

if __name__ == "__main__":
    with mp.workdps(60):
        main()
