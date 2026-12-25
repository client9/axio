"""Second evaluator for Experiment 07. Shares no code with the Rust program.

usage: python3 -I scripts/verify07.py RUN | --self-test

Checks every reported match against its own reference functions, and every
saved theorem on all triples 0-3. Prints no arm outcomes.
"""
import math
import pathlib
import re
import sys

LIMIT = 200_000  # longest recursion evaluated; longer points are skipped


class Skip(Exception):
    pass


def parse(text):
    tokens = re.findall(r"[()]|[^\s()]+", text)
    pos = 0

    def item():
        nonlocal pos
        t = tokens[pos]
        pos += 1
        if t != "(":
            return t
        out = []
        while tokens[pos] != ")":
            out.append(item())
        pos += 1
        return out

    tree = item()
    if pos != len(tokens):
        raise ValueError(f"trailing text in {text!r}")
    return tree


class Program:
    def __init__(self, texts):
        self.defs = [parse(t) for t in texts]
        self.runs = {}  # recursion values so far, by function and prefix

    def call(self, f, args):
        kind, arity, *rest = self.defs[f]
        if int(arity) != len(args):
            raise ValueError("wrong argument count")
        if kind == "def":
            return self.term(rest[0], args)
        *prefix, count = args
        if count > LIMIT:
            raise Skip
        key = (f, tuple(prefix))
        if key not in self.runs:
            self.runs[key] = [self.term(rest[0], prefix)]
        values = self.runs[key]
        while len(values) <= count:
            values.append(self.term(rest[1], [*prefix, len(values) - 1, values[-1]]))
        return values[count]

    def term(self, t, scope):
        if t == "0":
            return 0
        if isinstance(t, str):
            return scope[int(t[1:])]
        if t[0] == "s":
            return self.term(t[1], scope) + 1
        return self.call(int(t[0][1:]), [self.term(x, scope) for x in t[1:]])


def prime(n):
    return n > 1 and all(n % d for d in range(2, n))


def fib(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


# name: (inputs, yes-or-no, function). None marks an ignored input.
REFERENCES = {
    "predecessor": (1, False, lambda x: max(x - 1, 0)),
    "zero_test": (1, True, lambda x: x == 0),
    "addition": (2, False, lambda x, y: x + y),
    "doubling": (1, False, lambda x: 2 * x),
    "multiplication": (2, False, lambda x, y: x * y),
    "square": (1, False, lambda x: x**2),
    "cube": (1, False, lambda x: x**3),
    "triangular": (1, False, lambda x: sum(range(x + 1))),
    "power_of_two": (1, False, lambda x: 2**x),
    "factorial": (1, False, math.factorial),
    "truncated_subtraction": (2, False, lambda x, y: max(x - y, 0)),
    "exponentiation": (2, False, lambda x, y: x**y),
    "oddness": (1, True, lambda x: x % 2 == 1),
    "minimum": (2, False, min),
    "maximum": (2, False, max),
    "absolute_difference": (2, False, lambda x, y: abs(x - y)),
    "equality": (2, True, lambda x, y: x == y),
    "less_than": (2, True, lambda x, y: x < y),
    "floor_of_half": (1, False, lambda x: x // 2),
    "quotient": (2, False, lambda x, y: x // y if y else None),
    "remainder": (2, False, lambda x, y: x % y if y else None),
    "divisibility": (2, True, lambda x, y: x % y == 0 if y else None),
    "greatest_common_divisor": (2, False, math.gcd),
    "primality": (1, True, prime),
    "integer_square_root": (1, False, math.isqrt),
    "fibonacci": (1, False, fib),
    "binomial": (2, False, math.comb),
    "cantor_pairing": (2, False, lambda x, y: (x + y) * (x + y + 1) // 2 + y),
}
BASIC = list(REFERENCES)[:13]


def matches(name, program):
    arity, truth, rule = REFERENCES[name]
    top = 5 if name in BASIC else 30 if arity == 1 else 12
    f = len(program.defs) - 1
    grid = range(top + 1)
    points = [(x,) for x in grid] if arity == 1 else [(x, y) for x in grid for y in grid]
    got = [program.call(f, list(p)) for p in points]
    for swap in [False, True][:arity]:
        want = [rule(*(p[::-1] if swap else p)) for p in points]
        for flip in [False, True] if truth else [False]:
            if all(w is None or g == (int(not w) if flip else int(w)) for g, w in zip(got, want)):
                return True
    return False


def rows(path):
    lines = path.read_text().splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"))) for line in lines[1:]]


def verify(root):
    if not (root / "COMPLETE").exists():
        raise SystemExit("run is not complete")
    found = theorems = skipped = 0
    bad = []
    for path in sorted([*root.glob("*/references.tsv"), *root.glob("*/follow-up.tsv")]):
        for r in rows(path):
            if r["round"] == "-" or r["function"] not in REFERENCES:
                continue
            found += 1
            if not matches(r["function"], Program(r["definition"].split(" ; "))):
                bad.append(f"{path}: {r['function']}")
    for path in sorted(root.glob("*/theorems.tsv")):
        program = Program([r["definition"] for r in rows(path.parent / "vocabulary.tsv")])
        for r in rows(path):
            theorems += 1
            left, right = parse(r["lhs"]), parse(r["rhs"])
            for i in range(64):
                point = [i // 16, i // 4 % 4, i % 4]
                try:
                    if program.term(left, point) != program.term(right, point):
                        bad.append(f"{path}: theorem {r['theorem']} at {point}")
                        break
                except Skip:
                    skipped += 1
    return found, theorems, skipped, bad


def self_test():
    add = "(rec 2 $0 (s $2))"
    assert matches("addition", Program([add]))
    assert matches("multiplication", Program([add, "(rec 2 0 (f0 $0 $2))"]))
    assert not matches("maximum", Program([add]))
    assert matches("zero_test", Program(["(rec 1 0 (s 0))"]))  # other convention
    assert not matches("doubling", Program(["(rec 1 0 (s $1))"]))
    assert matches("doubling", Program(["(rec 1 0 (s (s $1)))"]))
    assert not matches("primality", Program(["(def 1 (s 0))"]))
    assert Program([add]).term(parse("(f0 $0 (s $1))"), [2, 3]) == 6
    assert len(REFERENCES) == 28 and len(BASIC) == 13
    print("self-test passed")


def main():
    sys.setrecursionlimit(20_000)
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    found, theorems, skipped, bad = verify(pathlib.Path(sys.argv[1]))
    for line in bad[:20]:
        print("FAIL", line)
    print(f"checked {found} matches and {theorems} theorems, {len(bad)} failed, {skipped} points skipped")
    raise SystemExit(bool(bad))


main()
