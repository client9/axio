"""Check every match reported by Experiment 08 with the second evaluator.

usage, from the repository root: python3 -I scripts/verify08.py RUN

Uses the evaluator and reference functions of verify07.py, which share no code
with the Rust program. Prints no arm outcomes.
"""
import pathlib
import sys

source = pathlib.Path("scripts/verify07.py").read_text()
assert source.endswith("\nmain()\n")
second = {"__name__": "second"}
exec(source[: -len("main()\n")], second)


def main():
    sys.setrecursionlimit(20_000)
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    second["self_test"]()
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
