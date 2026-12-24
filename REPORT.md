# Experiment 01 — The primitive recursive search space

**The 273 definitions represent exactly 108 functions at the default bounds.** Addition first appears at cost four. A different cost-four definition comes earlier and passes every addition example on inputs 0–1. One more input value separates them.

## Method

I ran the four release commands in the [reproduction instructions](README.md#reproduce-experiment-01) with rustc 1.97.1 (8bab26f4f), Cargo 1.97.1 (c980f4866) and host aarch64-apple-darwin. The runs used maximum arity 2, maximum cost 6, 10,000 fuel units per tuple, a million nodes and a 268,435,456-byte observation budget. Only the inclusive grid maximum M and output paths varied.

The [specification](docs/experiment-01.md#7-independent-checks-and-predictions) predicted 273 definitions and 69, 108 and 108 groups. The tables below give the measured Rust results. The release runs produced identical ordered IDs, costs, arities and syntax. All five files in the repeated default run matched byte for byte.

## Measurements

New groups count behaviors first observed at that cost, including arity in the comparison. The call column counts definitions with at least one call in the body, base or step.

| Cost | Direct | Recursive | Total | Cumulative | With calls | New M=1 | New M=2 | New M=5 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 5 | 0 | 5 | 5 | 0 | 5 | 5 | 5 |
| 3 | 5 | 11 | 16 | 21 | 0 | 7 | 10 | 10 |
| 4 | 5 | 22 | 27 | 48 | 0 | 13 | 20 | 20 |
| 5 | 15 | 33 | 48 | 96 | 10 | 18 | 30 | 30 |
| 6 | 89 | 88 | 177 | 273 | 128 | 26 | 43 | 43 |
| **Total** | **119** | **154** | **273** | **273** | **138** | **69** | **108** | **108** |

Each grid evaluated all 86 unary and 187 binary definitions successfully. There were zero overflows, fuel failures or exclusions. The table counts top-level evaluations before grouping.

| M | Evaluations | Unary groups | Binary groups | Total groups |
|---:|---:|---:|---:|---:|
| 1 | 920 | 17 | 52 | 69 |
| 2 | 1,941 | 29 | 79 | 108 |
| 5 | 7,248 | 29 | 79 | 108 |

I also cross-checked every release output against the independent Python enumeration used for the predictions, matching definitions by syntax with callee references expanded. All 10,109 tuple results across the three grids agreed. The repository's reproducible checks use Rust alone.

### Refinement

For each smaller group, I counted the distinct larger groups reached by its members. Every larger group had exactly one parent.

| Change | One child | Two children | Three children | Parents that split | Additional groups |
|---|---:|---:|---:|---:|---:|
| 0–1 to 0–2 | 35 | 29 | 5 | 34 | 39 |
| 0–2 to 0–5 | 108 | 0 | 0 | 0 | 0 |

Five parents each contributed two extra groups. That accounts for the difference between 34 splits and 39 additional groups.

### First witnesses and misleading matches

The IDs below refer to these runs. The integration tests locate witnesses by behavior and syntax.

| ID | Cost | Definition | Interpretation |
|---:|---:|---|---|
| 1 | 2 | `(def 1 $0)` | Identity |
| 8 | 3 | `(rec 1 0 $0)` | Truncated predecessor |
| 23 | 4 | `(rec 1 0 (s 0))` | Zero at zero and one elsewhere |
| 37 | 4 | `(rec 2 $0 (s $0))` | x at y=0 and x+1 otherwise |
| 39 | 4 | `(rec 2 $0 (s $2))` | Addition |

Functions 1 and 23 agree on 0 and 1. At 2 they return 2 and 1 respectively. Function 8 starts at zero and returns the last iteration index when the count is positive, giving predecessor.

Functions 37 and 39 are the only binary matches for addition on M=1. Both output 0,1,1,2 in grid order. At (1,2), function 37 returns 2 and function 39 returns 3. Only 39 matches throughout M=2 and M=5. Retaining the earliest representative of each M=1 group would have lost the genuine recurrence.

### Composition and dependence

The [integration tests](tests/experiment.rs) measured the following after enumeration. The group results agreed at M=2 and M=5.

- Of 273 definitions, 138 contain calls. The 135 call-free definitions cover 107 groups.
- Exactly one group first appeared through a call. It was also the only group without a call-free member. Function 204, `(def 2 (f8 $0))`, returns the truncated predecessor of the first input and ignores the second.
- Of 154 recursions, 39 have a step whose result changes when the prior result changes from 0 to 1 with the prefix and index held at zero. This includes returning the prior result unchanged.
- Of all 273 definitions, 176 ignore at least one argument. Replacing that coordinate by zero never changes the output. Each definition counted at most once in this measure.

Charging the full callee cost leaves little room for composition at cost six. The counts describe this grammar and price schedule. Selecting a useful vocabulary remains open.

## Mathematical conclusions

### Minimum cost of addition

A binary direct definition cheaper than four can afford only zero, a projection, or one successor of either. On (2,2) its value is at most 3. A cheaper recursion has unit-cost base and step. On that input the base is 0 or 2 and the step can return only zero, the fixed input, an index at most 1, or the prior result. It never exceeds 2. Neither form can produce 4.

Function 39 has base x and increments the prior result. Its equations are f(x,0) = x and f(x,y+1) = f(x,y)+1. Induction on y gives f(x,y) = x+y. This witness and the lower bound establish minimum cost four.

### Why 108 groups give an exact count

At these bounds, every function is affine on each region obtained by fixing which coordinates are zero and which are positive. The cost restrictions give a short proof.

A call costs at least four. A direct body costs at most five. Calls to cost-two definitions reduce to zero or a projection of the supplied arguments. Without other calls, only constants and variables with successor offsets remain. A more expensive callee must cost exactly three, take one argument and receive zero or a variable. It consumes the entire body budget. Such a unary direct callee returns 1 or successor. A unary recursion at cost three starts at zero and returns zero, index or prior result at each step, giving zero or truncated predecessor. Predecessor is affine separately at zero and on positive inputs.

In a recursion each of the base and step costs at most four. Any call there reduces to zero or its single argument. Write B for the base, a constant or a fixed input plus a constant. With index i, prior result r and constant c ≥ 0, the possible steps give these closed forms.

| Step | Value after y > 0 steps |
|---|---|
| c | c |
| x+c, for fixed input x | x+c |
| i+c | y−1+c |
| r+c | B+cy |

At y=0 the result is B. Every case is affine on each region. Only the last step depends on r, so the two prior-result probes suffice.

In each region, set the positive coordinates to 1. Raising each separately to 2 and subtracting the initial value recovers its coefficient. The initial value and coefficients determine the function everywhere in the region. The all-zero region needs just one value. All these probes occur on M=2. Fixing a coordinate to zero preserves the same property, so the ignored-input check also extends to all inputs.

By [exhaustiveness](docs/experiment-01.md#enumeration-and-completeness), the completed M=2 partition therefore counts exactly **29 unary and 79 binary functions**. The argument depends on these costs and bounds. Agreement on a finite sample alone gives no such guarantee for a larger search.

## Resource checks

The default budget estimate is 8 × (86 × 6 + 187 × 36) = 57,984 bytes. The CLI accepted that exact limit and rejected 57,983 bytes. A one-node cap also stopped generation. Neither rejected run produced a completion marker. In a separate test with two fuel units per tuple, five definitions completed and 268 were excluded from groups. Their IDs and syntax remained unchanged.
