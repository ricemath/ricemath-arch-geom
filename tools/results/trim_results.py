"""Keep the native fixture rows of the first LIMIT function numbers; rewrite the END count.

Languages that wait for the polygon tool bindings replay only these rows.
Usage: trim_results.py LIMIT < results.tsv > trimmed.tsv
"""
import sys


def main() -> None:
    """Filter standard input to standard output."""
    limit = int(sys.argv[1])
    rows = [line for line in sys.stdin.read().splitlines() if not line.startswith("END ")]
    kept = [line for line in rows if int(line.split("\t")[2]) < limit]
    sys.stdout.write("\n".join([*kept, f"END {len(kept)}"]) + "\n")


if __name__ == "__main__":
    main()
