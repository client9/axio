"""Check every match reported by Experiment 09 with the second evaluator.

usage, from the repository root: python3 -I scripts/verify09.py RUN

Uses the evaluator and reference functions of verify07.py, which share no code
with the Rust program. Prints no arm outcomes.
"""
import math
import pathlib
import sys

source = pathlib.Path("scripts/verify07.py").read_text()
assert source.endswith("\nmain()\n")
second = {"__name__": "second"}
exec(source[: -len("main()\n")], second)


def divisors(x):
    return [d for d in range(1, x + 1) if x % d == 0]


# The six fresh functions, written separately from the Rust ones.
FRESH = {
    "least_common_multiple": (2, False, math.lcm),
    "number_of_divisors": (1, False, lambda x: len(divisors(x))),
    "perfect_square_test": (1, True, lambda x: math.isqrt(x) ** 2 == x),
    "power_of_two_test": (1, True, lambda x: x > 0 and x & (x - 1) == 0),
    "floor_of_third": (1, False, lambda x: x // 3),
    "collatz_step": (1, False, lambda x: 3 * x + 1 if x % 2 else x // 2),
}
second["REFERENCES"].update(FRESH)


def main():
    sys.setrecursionlimit(20_000)
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    root = pathlib.Path(sys.argv[1])
    if not (root / "COMPLETE").exists():
        raise SystemExit("run is not complete")
    checked, skipped, bad = 0, 0, []
    for path in sorted(root.glob("*/references.tsv")):
        rows = second["rows"](path)
        if [r["function"] for r in rows] != list(second["REFERENCES"]):
            bad.append(f"{path}: wrong list")
        for r in rows:
            if r["definition"] == "-":
                continue
            checked += 1
            try:
                good = second["matches"](r["function"], second["Program"](r["definition"].split(" ; ")))
            except second["Skip"]:
                skipped += 1
                continue
            if not good:
                bad.append(f"{path}: {r['function']}")
    for line in bad:
        print("FAIL", line)
    print(f"checked {checked} matches, {len(bad)} failed, {skipped} skipped")
    raise SystemExit(bool(bad) or not checked)


main()
