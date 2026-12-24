# Experiment 02 — Which functions earn a cheaper call?

**Multiplication appeared at cost 9 under the original rules and cost 6 when the system selected addition for reuse.** A second round selected multiplication among seven functions. The resulting search produced squares, cubes, exponentiation and factorials. The system generated the programs and selected references. An independent observer supplied the names and the mathematical arguments below.

## Reading the search log

Start with `run-02/discoveries.md` for a chronological index. The following entries come from `run-02/followup.tsv`. The header is row 1, so fN is on row N+2. Look up called functions in the **same run**. IDs can differ between runs. A new vocabulary can make shorter constructions available later, so costs can decrease between rounds.

| Row | ID | First match | Cost | Generated definition |
|---:|---:|---|---:|---|
| 10 | 8 | Predecessor | 3 | `(rec 1 0 $0)` |
| 28 | 26 | Zero test | 4 | `(rec 1 (s 0) 0)` |
| 41 | 39 | Addition | 4 | `(rec 2 $0 (s $2))` |
| 59 | 57 | Doubling | 5 | `(def 1 (f39 $0 $0))` |
| 294 | 292 | Multiplication | 6 | `(rec 2 0 (f39 $0 $2))` |
| 394 | 392 | Square | 5 | `(def 1 (f292 $0 $0))` |
| 406 | 404 | Triangular number | 5 | `(def 1 (f324 $0 $0))` |
| 551 | 549 | Power of two | 6 | `(def 1 (f328 (s 0) $0))` |
| 1,818 | 1816 | Factorial | 7 | `(rec 1 (s 0) (f320 $1 $0))` |
| 3,364 | 3362 | Truncated subtraction | 7 | `(rec 2 $0 (f8 $2))` |
| 3,682 | 3680 | Exponentiation | 7 | `(rec 2 (s 0) (f292 $2 $0))` |
| 5,610 | 5608 | Cube | 8 | `(def 1 (f292 $0 (f292 $0 $0)))` |
| 7,035 | 7033 | Oddness | 8 | `(rec 1 0 (f26 $1))` |

### How to check the witnesses

For binary recursion the step receives x, the iteration index i and the prior result r. For unary recursion it receives just i and r.

- **Addition → multiplication → powers.** Function 39 increments x a total of y times. Function 292 starts at zero and replaces r by x+r. After i iterations its value is ix by induction. Function 392 calls this with the same input twice. Function 5608 multiplies that square by the input again. Function 3680 starts at 1 and replaces r by rx, yielding x raised to y, including 0⁰ = 1 under this recurrence.
- **Factorial.** Function 320, `(rec 2 $0 (f39 $0 $2))`, starts at x and adds x another y times. Thus f320(x,y) = x(y+1). Function 1816 begins at 1 and calls f320(r,i). Each step multiplies the accumulated result by i+1, giving i! after i steps. This construction uses a shifted product.
- **Triangular numbers and powers of two.** Function 324 starts at x and adds indices 0 through y−1. Setting both inputs to n gives n(n+1)/2. Function 328 starts at x and doubles the accumulator y times. Function 549 fixes x at 1.
- **Other functions.** Function 8 returns the final index, with zero as its base. Iterating it y times from x gives max(x−y,0). Function 26 returns 1 only at zero. Iterating it from zero alternates 0 and 1. Doubling follows directly from x+x.

The six other checks found no confirmed match in this follow-up for floor division by two, minimum, maximum, absolute difference, equality or strict less-than. A missed match does not establish impossibility.

## Controlled comparison

I used the [Experiment 01 language](experiment-01.md) with maximum arity two. An ordinary call costs one plus the callee's full cost plus argument costs. A selected reference costs one for the call, one for the callee and the same argument costs. Evaluation semantics and fuel charges are unchanged.

1. Generate the full-cost archive through cost 8. Its 4,556 definitions give 328 sampled behaviors on inputs 0–5. Make the first representative of each of the 35 behaviors reached through cost 4 eligible for a single discounted slot. Keep every definition.
2. **Frequency** counts occurrences of a candidate as a callee in one cheapest construction per new behavior at costs 5–8, expanding referenced definitions. **Compression** scores (d−1)u−d for original cost d and usage count u, charging once for storing the definition. **Diversity** counts distinct output values over the candidate's grid. It favors functions with many different results and gives binary functions more input combinations. Prefer lower IDs on ties.
3. Freeze those choices. Independently score the same net savings formula on one cheapest full-cost construction per new behavior at costs 9–10. This held-out set has 1,019 constructions and stays fixed across trials. Choosing the last instead of the first cheapest representative in training leaves all three choices unchanged.
4. Start each search from the same 48 definitions through cost 4 and rebuild expression buckets at the new prices. Count each definition once, preserving the seed IDs. Stop at 15,820 definitions including the seed, the size of the original search through cost 9. This equalizes the number of candidates examined. It does not equalize elapsed time or fuel consumed. Discounted searches stop partway through cost 9, so tie order can affect their totals.
5. Try every one of the 35 eligible choices. Averaging over the relevant subset gives the exact expected result for a uniform random choice, including controls matched by arity and original cost.

| Selection | Discounted function | Groups on 0–5 | Outside training | Held-out net savings | Multiplication cost |
|---|---|---:|---:|---:|---:|
| Full price | None | 666 | 338 | 0 | 9 |
| Frequency and compression | Predecessor | 642 | 314 | 155 | 9 |
| Diversity | Addition | 630 | 302 | 137 | 6 |
| Uniform over all 35 | Varies | 600.03 | 272.03 | 41.63 | 8.91 |
| Uniform over 15 binary cost-4 choices | Varies | 650.93 | 322.93 | 25.20 | 8.80 |
| Uniform over 3 unary cost-3 choices | Varies | 539.33 | 211.33 | 49.67 | 9 |

Predecessor earned 30 training uses and a net score of 57. Addition earned just one use and scored −1. It won on diversity with 11 distinct outputs. It moved multiplication from ID 10939 to 292, triangular numbers and powers of two from cost 10 to 7, and left fewer distinct groups overall. Discounting predecessor moved truncated subtraction from cost 7 to 5. The largest group count, 913, came from discounting `(rec 2 0 (s $0))`, which returns zero at y=0 and x+1 otherwise. The choice of what to reward matters.

The separate full-price search through cost 10 completed all 52,755 definitions, producing 1,347 sampled behaviors. The first multiplication match was `(rec 2 0 (f39 $0 $2))` at cost 9. Every cheaper candidate completed and disagreed with multiplication somewhere on the grid. Together with the recurrence above this establishes minimum cost 9 for the original grammar at arity bound two.

## Exploratory second round

After inspecting the first results I extended the diversity policy. Keep the first winner, enumerate through cost 6 and promote every group representative with more distinct outputs than the previous maximum of 11. The seven selected IDs were 92, 292, 304, 320, 324, 328 and 336. The system then enumerated through cost 8 with all eight discounts. The procedure is exploratory and uses a larger vocabulary and budget than the controlled trials. Human arithmetic labels enter only in the [observer](../experiments/experiment02/observer.rs) after each search.

Of 19,087 definitions, 18,548 completed and formed 2,826 groups on 0–5. The remaining 539 ran out of fuel. The first matches above are witnesses. Incomplete evaluations limit conclusions about minimal costs. The proof of grid sufficiency in Experiment 01 applies only to its original bounds.

All discovery grids use inclusive inputs 0–5, last coordinate fastest. Each tuple receives 10,000 fuel units in the controlled runs and 100,000 in the second round. For each member matching a reference, the observer checks every tuple through 8 with a separate limit of 250 million units per tuple, stopping at the first mismatch or failure. Two of three factorial candidates completed that check. The third exhausted fuel. In the control discounting f27, one apparent oddness match failed the larger grid. The mathematical arguments above justify the listed programs independently of sampling.

## Reproduction and files

Use fresh directories. The experiment uses the same dependency-free Rust crate as the baseline.

```sh
cargo test --offline --all-targets
cargo run --release --offline --bin experiment02 -- run-02
cargo run --release --offline --bin experiment02 -- run-02-repeat
diff -r run-02 run-02-repeat
```

The two release runs matched byte for byte. Only read runs with a `COMPLETE` marker. Experiment 01 still generates the original full-cost search. For its separate cost-10 TSV tables, run `cargo run --release --offline --bin experiment01 -- --max-cost 10 --out run-02-baseline`.

| File inside run-02 | What to look for |
|---|---|
| `discoveries.md` | Chronological index for the second round |
| `followup.tsv` | Every definition in that round, including failures |
| `search/full10.tsv`, `search/baseline.tsv` | Full-cost logs through costs 10 and 9 |
| `search/39.tsv`, `search/8.tsv` | Searches discounting addition and predecessor. Each other candidate has its own numbered log. |
| `arithmetic.tsv` | All 19 reference checks per search, including misses and unresolved validations |
| `policies.tsv`, `trials.tsv` | Policy decisions, usage, compression and behavior counts |
| `promotions.tsv` | Each second-round selection and its output diversity |

In a search log, filter `behavior` to `new` for first appearances. The `outputs_5` vector is stored on that row. For a repeat, use `group` to find the original ID. Filter `check_8` to `matches` for confirmed arithmetic examples. A blank label can still describe an interesting function outside the observer's vocabulary.
