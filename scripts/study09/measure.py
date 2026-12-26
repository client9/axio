"""Exploratory study for Experiment 09. See docs/experiment-09-study.md.

usage: python3 -I scripts/study09/measure.py pick|check TABLE ... [-- MEASURE ...]

TABLE comes from the program changed by collect.patch. `pick` scores every
measure. `check` scores only the measures named after `--`.
"""
import statistics as st
import sys


def load(path):
    lines = open(path).read().splitlines()
    head = lines[0].split("\t")
    rows = [dict(zip(head, l.split("\t"))) for l in lines[1:]]
    for r in rows:
        for k in head:
            if k not in ("names", "definition", "pair"):
                r[k] = float(r[k])
    return rows


# Fixed before any payoff was seen. Larger is better.
MEASURES = {
    # The function itself
    "cheapest": lambda r: -r["cost"],
    "least work": lambda r: -r["work"],
    "distinct outputs": lambda r: r["distinct"],
    "simple laws": lambda r: r["laws"],
    "not straight, then cheapest": lambda r: -r["cost"] - 100 * r["straight"],
    # Its place in what has been found
    "ways found": lambda r: r["copies"],
    "ways found, per cost": lambda r: r["copies"] / 2 ** r["cost"],
    "uses": lambda r: r["uses"],
    "uses x saving": lambda r: r["uses"] * (r["cost"] - 1),
    "uses x ways found": lambda r: r["uses"] * r["copies"],
    # What a trial with it reaches
    "new": lambda r: r["new"],
    "shorter": lambda r: r["shorter"],
    "total saved": lambda r: r["saved"],
    "new, rare": lambda r: r["new_rare"],
    "shorter, rare": lambda r: r["shorter_rare"],
    "new, not straight": lambda r: r["new_bent"],
    "shorter, not straight": lambda r: r["shorter_bent"],
    "share of new not straight": lambda r: r["new_bent"] / r["new"] if r["new"] >= 20 else 0,
    "new x ways found": lambda r: r["new_copies"],
    "shorter x ways found": lambda r: r["shorter_copies"],
    "saved x ways found": lambda r: r["saved_copies"],
    "depth kept": lambda r: r["complete"],
}


def top(rows, f, n, pay):
    # Ties are averaged over, so the order of the table cannot help.
    groups = {}
    for r in rows:
        groups.setdefault(f(r), []).append(pay(r))
    total, left = 0.0, n
    for key in sorted(groups, reverse=True):
        g = groups[key]
        take = min(left, len(g))
        total += take * st.mean(g)
        left -= take
        if not left:
            break
    return total / n


def main():
    mode, *rest = sys.argv[1:]
    named = rest[rest.index("--") + 1 :] if "--" in rest else list(MEASURES)
    paths = rest[: rest.index("--")] if "--" in rest else rest
    if mode == "check" and "--" not in rest:
        raise SystemExit("name the measures to check")
    single = lambda r: r["pay"]
    both = lambda r: r["pay"] + float(r["pair"])
    tables = [load(p) for p in paths]
    for p, rows in zip(paths, tables):
        some = [r for r in rows if r["pair"] != "-"]
        ranked = sorted(map(single, rows), reverse=True)
        print(f"{p.split('/')[-1]}: {len(rows)} candidates, {sum(map(bool, ranked))} pay alone, best {ranked[0]:.0f}, average {st.mean(ranked):.3f}, best ten {st.mean(ranked[:10]):.2f}; "
              f"with pairs {len(some)}, {sum(both(r) > 0 for r in some)} pay, average {st.mean(map(both, some)):.3f}, best ten {st.mean(sorted(map(both, some), reverse=True)[:10]):.2f}")
    print(f"{'first ten, payoff alone | with pairs among the cheapest':58}" + "  ".join(p.split("/")[-1][:-4].rjust(11) for p in paths))
    lines = []
    for name in named:
        f = MEASURES[name]
        cells, lift = [], []
        for rows in tables:
            some = [r for r in rows if r["pair"] != "-"]
            a, b = top(rows, f, 10, single), top(some, f, 10, both)
            cells.append(f"{a:5.2f}|{b:5.2f}")
            best = st.mean(sorted(map(single, rows), reverse=True)[:10]) or 1
            lift.append(a / best)
        lines.append((min(lift), sum(lift), f"{name:58}" + "  ".join(cells)))
    for *_, text in sorted(lines, reverse=True):
        print(text)


main()
