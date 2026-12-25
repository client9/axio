"""Recount the winning trials of Experiment 07 version 2.

usage: python3 -I scripts/verify07v2.py RUN

Rebuilds each winning trial from the saved kept functions and targets: the
enumeration order, the evaluation limits and the count. Shares no code with
the Rust program. Prints no scores.
"""
import pathlib
import re
import sys
from concurrent.futures import ProcessPoolExecutor

GRID = 5
FUEL = 100_000


class Empty(Exception):
    """Out of fuel."""


def parse(text):
    tokens = re.findall(r"[()]|[^\s()]+", text)[::-1]

    def item():
        t = tokens.pop()
        if t != "(":
            return t
        out = []
        while tokens[-1] != ")":
            out.append(item())
        tokens.pop()
        return tuple(out)

    return item()


class Language:
    """Functions are numbered as they appear, and equal ones share a number.

    Expressions are "0", an input number, ("s", e) or (function, e, ...).
    """

    def __init__(self):
        self.defs = []
        self.index = {}
        self.runs = {}
        self.direct = {}

    def define(self, d):
        if d not in self.index:
            self.index[d] = len(self.defs)
            self.defs.append(d)
        return self.index[d]

    def load(self, text):
        """Add a standalone definition. Returns the number of its last part."""
        ids = []

        def expr(t):
            if t == "0":
                return t
            if isinstance(t, str):
                return int(t[1:])
            head = "s" if t[0] == "s" else ids[int(t[0][1:])]
            return (head, *map(expr, t[1:]))

        for part in text.split(" ; "):
            kind, arity, *rest = parse(part)
            ids.append(self.define((kind, int(arity), *map(expr, rest))))
        return ids[-1]

    # Evaluation returns a value and its cost: one unit for each expression
    # node, function call and iteration.
    def call(self, f, args):
        d = self.defs[f]
        if d[0] == "def":
            key = (f, args)
            if key not in self.direct:
                try:
                    v, c = self.term(d[2], args)
                    self.direct[key] = (v, c + 1)
                except Empty:
                    self.direct[key] = None
            if self.direct[key] is None:
                raise Empty
            return self.direct[key]
        prefix, count = args[:-1], args[-1]
        key = (f, prefix)
        if key not in self.runs:
            v, c = self.term(d[2], prefix)
            self.runs[key] = [(v, c + 1)]
        row = self.runs[key]
        while len(row) <= count:
            v, c = row[-1]
            if c > FUEL:
                raise Empty
            w, extra = self.term(d[3], (*prefix, len(row) - 1, v))
            row.append((w, c + extra + 1))
        return row[count]

    def term(self, t, scope):
        if t == "0":
            return 0, 1
        if isinstance(t, int):
            return scope[t], 1
        args, cost = [], 1
        for x in t[1:]:
            v, c = self.term(x, scope)
            args.append(v)
            cost += c
        if cost > FUEL:
            raise Empty
        if t[0] == "s":
            return args[0] + 1, cost
        v, c = self.call(t[0], tuple(args))
        if cost + c > FUEL:
            raise Empty
        return v, cost + c

    def outputs(self, f):
        n = GRID + 1
        points = [(x,) for x in range(n)]
        if self.defs[f][1] == 2:
            points = [(x, y) for x in range(n) for y in range(n)]
        out = []
        try:
            for p in points:
                v, c = self.call(f, p)
                if c > FUEL or v >= 2**64:
                    return None
                out.append(v)
        except Empty:
            return None
        return tuple(out)


def enumerate_from(lang, kept, budget):
    """Definitions in cost order, with kept functions called at price one."""
    calls = [(f, 1) for f in kept]
    rows = {w: [[]] for w in range(4)}
    out = []

    def expressions(width, cost):
        while len(rows[width]) <= cost:
            k = len(rows[width])
            if k == 1:
                rows[width].append(["0", *range(width)])
                continue
            row = rows[width]
            new = [("s", x) for x in row[k - 1]]
            for f, price in calls:
                left = k - 1 - price
                if lang.defs[f][1] == 1:
                    if left >= 1:
                        new += [(f, x) for x in row[left]]
                else:
                    for i in range(1, left):
                        new += [(f, x, y) for x in row[i] for y in row[left - i]]
            row.append(new)
        return rows[width][cost]

    def layer(k):
        for arity in (1, 2):
            for body in expressions(arity, k - 1):
                yield ("def", arity, body)
            for b in range(1, k - 1):
                for base in expressions(arity - 1, b):
                    for step in expressions(arity + 1, k - 1 - b):
                        yield ("rec", arity, base, step)

    cost = 1
    while True:
        for d in layer(cost):
            if len(out) == budget:
                return out
            f = lang.define(d)
            out.append(f)
            if f not in kept:
                calls.append((f, cost))
        cost += 1


def recount(job):
    kept, size, targets, own, score = job
    lang = Language()
    found = {lang.outputs(f) for f in enumerate_from(lang, [lang.load(t) for t in kept], size)}
    n = GRID + 1
    swap = own if len(own) == n else tuple(own[i % n * n + i // n] for i in range(n * n))
    return len((found & targets) - {own, swap}) == score


def rows(path):
    lines = path.read_text().splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"))) for line in lines[1:]]


def vector(text):
    return tuple(map(int, text.split(",")))


def main():
    sys.setrecursionlimit(20_000)
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    arm = pathlib.Path(sys.argv[1]) / "shortening"
    targets = {}
    for r in rows(arm / "targets.tsv"):
        targets.setdefault(r["round"], set()).add(vector(r["outputs"]))
    size = {r["round"]: int(r["trial_definitions"]) for r in rows(arm / "rounds.tsv")}
    jobs, kept = [], []
    for k in rows(arm / "kept.tsv"):
        kept.append(k["definition"])
        n = k["after_round"]
        jobs.append((list(kept), size[n], targets.get(n, set()), vector(k["outputs"]), int(k["score"])))
    with ProcessPoolExecutor(5) as pool:
        good = list(pool.map(recount, jobs))
    print(f"recounted {len(good)} winning trials, {good.count(False)} differ")
    raise SystemExit(not all(good) or not good)


if __name__ == "__main__":
    main()
