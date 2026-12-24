#!/usr/bin/env python3
"""Test checked equations by running the stored recurrences.

This tool shares no code with the Rust evaluator, prover or checker. It uses
arbitrary-precision integers and no closed forms. Passing is evidence about
the tested points. It proves neither an equation nor the checker.

usage: verify06.py RUN REPORT     check RUN/theorems.tsv, write a new REPORT
       verify06.py --self-test    check the evaluator and a planted error
"""
import random
import sys

WIDTH = 3
GRID = range(5)
SEED = 6
EXTRA = 24
EXTRA_MAX = 12
STEPS = 200_000  # recursion steps and calls allowed per side and point
BITS = 4_096  # larger values are skipped
CACHE = 3_000_000  # stored recurrence values


class Limit(Exception):
    pass


def parse(text):
    """Read one tree: ints are variables, "0" is zero, tuples are nodes."""
    tokens = text.replace("(", " ( ").replace(")", " ) ").split()
    at = 0

    def tree():
        nonlocal at
        token = tokens[at]
        at += 1
        if token == "0":
            return "0"
        if token.startswith("$"):
            return int(token[1:])
        if token != "(":
            raise ValueError(f"unexpected {token!r}")
        head = tokens[at]
        at += 1
        if head in ("def", "rec"):
            head = (head, int(tokens[at]))
            at += 1
        items = []
        while tokens[at] != ")":
            items.append(tree())
        at += 1
        return (head, *items)

    result = tree()
    if at != len(tokens):
        raise ValueError("trailing text")
    return result


class Machine:
    def __init__(self, vocabulary):
        self.defs = {}
        for line in vocabulary.splitlines()[1:]:
            name, _, text = line.split("\t")
            (kind, arity), *body = parse(text)
            if len(body) != (2 if kind == "rec" else 1):
                raise ValueError("bad definition")
            self.defs[f"f{name}"] = (kind, arity, body)
        self.tables = {}
        self.stored = 0
        self.steps = 0

    def spend(self):
        self.steps += 1
        if self.steps > STEPS:
            raise Limit

    def value(self, tree, scope):
        if tree == "0":
            return 0
        if isinstance(tree, int):
            return scope[tree]
        head, *children = tree
        args = [self.value(c, scope) for c in children]
        if head == "s":
            if len(args) != 1:
                raise ValueError("bad successor")
            return args[0] + 1
        return self.call(head, args)

    def call(self, name, args):
        kind, arity, body = self.defs[name]
        if len(args) != arity:
            raise ValueError("wrong argument count")
        self.spend()
        if kind == "def":
            return self.value(body[0], args)
        *prefix, count = args
        # f(prefix, 0) = base and f(prefix, n + 1) = step(prefix, n, f(prefix, n)).
        # The table keeps every value from 0 up to the largest count reached.
        table = self.tables.get((name, *prefix))
        if table is None:
            table = self.tables[(name, *prefix)] = [self.value(body[0], prefix)]
        while len(table) <= count:
            self.spend()
            n = len(table) - 1
            result = self.value(body[1], [*prefix, n, table[n]])
            if result.bit_length() > BITS:
                raise Limit
            table.append(result)
            self.stored += 1
        return table[count]

    def run(self, tree, point):
        """Return None when a limit stops the evaluation."""
        self.steps = 0
        if self.stored > CACHE:
            self.tables.clear()
            self.stored = 0
        try:
            return self.value(tree, point)
        except Limit:
            return None


def points():
    grid = [(x, y, z) for x in GRID for y in GRID for z in GRID]
    source = random.Random(SEED)
    extra = set()
    while len(extra) < EXTRA:
        point = tuple(source.randint(0, EXTRA_MAX) for _ in range(WIDTH))
        if max(point) not in GRID:
            extra.add(point)
    return grid, sorted(extra)


def check(vocabulary, theorems):
    """Yield (id, small done, small skipped, large done, large skipped, failure)."""
    machine = Machine(vocabulary)
    grid, extra = points()
    known = {}

    def values(text):
        if text not in known:
            tree = parse(text)
            known[text] = [machine.run(tree, p) for p in (*grid, *extra)]
        return known[text]

    for line in theorems.splitlines()[1:]:
        name, left, right = line.split("\t")
        counts = [0, 0, 0, 0]
        failure = "-"
        for i, (p, a, b) in enumerate(zip((*grid, *extra), values(left), values(right))):
            missing = a is None or b is None
            counts[(0 if i < len(grid) else 2) + missing] += 1
            if not missing and a != b and failure == "-":
                failure = f"{p} {a} != {b}"
        yield name, *counts, failure


def fnv(data):
    h = 0xCBF29CE484222325
    for byte in data:
        h = ((h ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def self_test():
    vocabulary = (
        "function\tselected\tdefinition\n"
        "0\ttrue\t(rec 2 $0 (s $2))\n"
        "1\ttrue\t(rec 2 0 (f0 $2 $0))\n"
        "2\ttrue\t(rec 2 (s 0) (f1 $2 $0))\n"
        "3\ttrue\t(def 2 (f0 $1 (s $1)))\n"
        "4\ttrue\t(rec 1 0 $0)\n"
    )
    m = Machine(vocabulary)
    for x in range(7):
        for y in range(7):
            assert m.call("f0", [x, y]) == x + y
            assert m.call("f1", [x, y]) == x * y
            assert m.call("f2", [x, y]) == x**y
            assert m.call("f3", [x, y]) == 2 * y + 1
        assert m.call("f4", [x]) == max(x - 1, 0)
    assert m.run(parse("(f0 (s $0) $1)"), [2**70, 3, 0]) == 2**70 + 4
    assert m.run(parse("(f2 $0 (f2 $0 $0))"), [9, 0, 0]) is None  # too large
    rows = list(
        check(
            vocabulary,
            "candidate\tlhs\trhs\n"
            "0\t(f0 $0 $1)\t(f0 $1 $0)\n"
            "1\t(f2 $0 $1)\t(f2 $1 $0)\n"
            "2\t(f0 $0 $0)\t(f0 $0 (f1 $0 (f2 0 $1)))\n",
        )
    )
    assert rows[0][1:] == (len(GRID) ** 3, 0, EXTRA, 0, "-")
    assert rows[1][-1] != "-" and rows[2][-1] != "-"


def main(args):
    if args == ["--self-test"]:
        self_test()
        print("self-test passed")
        return 0
    if len(args) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    run, report = args
    with open(f"{run}/vocabulary.tsv", "rb") as f:
        vocabulary = f.read()
    with open(f"{run}/theorems.tsv", "rb") as f:
        theorems = f.read()
    rows = list(check(vocabulary.decode(), theorems.decode()))
    failed = [r for r in rows if r[-1] != "-"]
    # An equation with no completed point has not been tested at all.
    untested = [r for r in rows if r[1] + r[3] == 0]
    status = "fail" if failed or untested or not rows else "pass"
    totals = [sum(r[i] for r in rows) for i in range(1, 5)]
    partial = sum(1 for r in rows if r[2] or r[4])
    with open(report, "x", encoding="ascii") as f:
        f.write(f"status\t{status}\ntheorems\t{fnv(theorems)}\n")
        f.write(f"vocabulary\t{fnv(vocabulary)}\n")
        f.write("candidate\tgrid_done\tgrid_skipped\textra_done\textra_skipped\tfailure\n")
        for r in rows:
            f.write("\t".join(map(str, r)) + "\n")
    print(
        f"{status}: {len(rows)} equations, {len(failed)} failed, {len(untested)} untested, "
        f"{partial} with skipped points. Grid {totals[0]} done, {totals[1]} skipped. "
        f"Larger inputs {totals[2]} done, {totals[3]} skipped."
    )
    return 0 if status == "pass" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
