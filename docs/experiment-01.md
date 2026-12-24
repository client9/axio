# Experiment 01 — The primitive recursive search space

## Implementation brief

Build a Rust library and command-line program that enumerate small primitive recursive functions from first principles. Test it offline, run the three specified grids and write a reproducible report. Use stable Rust, edition 2021, and the standard library exclusively. Exclude third-party dependencies (including development dependencies), unsafe code, external executables at runtime, network access and trained models.

The generator receives the grammar, costs and search bounds. It receives no target functions, example outputs, human mathematical labels or heuristics based on those labels. A separate observer identifies known functions after generation. Changing the grid or fuel must preserve the ordered sequence of definitions and their IDs.

### Research questions

1. How many definitions and new behaviors appear at each cost?
2. When does addition first appear, and how early can a finite sample suggest the wrong identification?
3. Which groups split as the maximum input grows from 1 to 2 to 5? Can we prove that a finite grid separates every function in this bounded language?
4. How much does composition contribute when each call pays for its callee in full? How often do steps depend on the accumulator and definitions ignore inputs?

This is a baseline for later work on selecting a useful vocabulary. Exhaustive generation guarantees that every affordable construction appears. The system makes no decision about which functions deserve reuse.

Sections 1–2 specify the mathematics. Sections 3–5 specify observable behavior and reproducibility. Section 6 recommends a Rust design. Sections 7–8 give independent checks, acceptance tests and deliverables.

## 1. Mathematical language

Use a single first-order expression language for direct bodies, bases and steps. All values are natural numbers, including zero. The enclosing definition supplies the argument scope. S-expressions are canonical output syntax.

| Printed form | Semantics |
|---|---|
| `0` | Natural number zero |
| `$j` | Argument at zero-based position j |
| `(s e)` | Successor of e |
| `(f7 e0 e1)` | Call definition 7 with two evaluated arguments |
| `(def n body)` | Evaluate body with n arguments |
| `(rec n base step)` | Recur on the last of n arguments |

Variables implement projection. Calls implement composition. Only earlier definitions can be called. Primitive recursion is the only way to iterate within a definition. Every valid program terminates mathematically, although practical evaluation may exceed resource limits.

### Recursion semantics

For arity n ≥ 1, split the arguments into a fixed prefix p of length n−1 and a final count y.

~~~text
r = eval(base, p)
for i in 0 .. y excluding y
    r = eval(step, [p…, i, r])
return r
~~~

The base sees n−1 arguments. The step sees n+1 arguments, with the iteration index at position n−1 and the previous result at position n. The final count is unavailable inside both expressions.

| Definition | Interpretation for tests |
|---|---|
| `(def 1 $0)` | Identity |
| `(rec 1 0 $0)` | Predecessor with predecessor of zero equal to zero |
| `(rec 2 $0 (s $2))` | Addition |
| `(rec 2 0 (f7 $0 $2))` | Multiplication if f7 denotes addition (illustrative ID only) |

In the third example, inputs 3 and 4 give the initial result 3, then 4, 5, 6 and 7. Section 7 justifies the identification for all inputs.

## 2. Description cost and search bounds

Use maximum definition arity A=2 and maximum cost K=6 by default. Definition arities range from 1 through A. Expression scope widths range from 0 through A+1. Width zero permits closed expressions in unary recursion bases.

| Construct | Cost |
|---|---:|
| Zero or positional argument | 1 |
| Successor | 1 + child cost |
| Call | 1 + callee definition cost + sum of argument costs |
| Direct definition | 1 + body cost |
| Recursive definition | 1 + base cost + step cost |

Count every occurrence even when nodes share storage. Charging the callee's full definition at every call gives a fixed baseline before introducing cheap references to selected functions. This choice affects the discovery order.

Identity costs 2. Predecessor costs 3. Addition costs 4. The multiplication example costs 9 because its step costs 1+4+1+1 and the base costs 1. This establishes an upper bound on the minimum cost of multiplication. A cost-9 run is outside the required experiment.

## 3. Exhaustive generation and order

Assign zero-based function IDs in emission order. Emit each structurally distinct definition exactly once. The following loops define the order, including ties within a cost. E[w,k] lists expressions valid at available scope width w and exact cost k. Each eligible expression appears once per applicable bucket.

~~~text
for k from 1 through K
    for n from 1 through A
        for body in E[n,k−1]
            emit Direct(n, body)
        for b from 1 through k−2
            for base in E[n−1,b]
                for step in E[n+1,k−1−b]
                    emit Recursive(n, base, step)
    if k < K
        for w from 0 through A+1
            populate E[w,k]
~~~

Zero-cost buckets and impossible ranges are empty. Guard subtraction before computing unsigned bounds. For expressions of cost 1 emit zero followed by variables in ascending order. For larger costs proceed as follows.

1. Emit successors of each expression in E[w,k−1].
2. Visit earlier callees by increasing ID. For a callee of arity m and cost d, skip it if k < 1+d+m.
3. Enumerate every ordered split of k−1−d into m positive costs, in lexicographic order.
4. For each split take the Cartesian product of the corresponding E buckets at width w. Vary the rightmost argument fastest. Repetition is legal. Construct a call for every tuple.

Every child has smaller cost than its parent. Every valid root has a constructor and cost split covered by these loops. Include a short inductive completeness argument in the README. Avoid pruning trivial recursions, ignored arguments, aliases or observed duplicates. They contribute to the counts.

## 4. Evaluation and observation

Use u64 inputs and outputs, checked successor and an iterative recursion loop. Evaluate arguments left to right. Charge one fuel unit per definition entry, one per visited expression node and one per iteration. Share fuel across nested calls. Reset it for each top-level input. Permit an exact fit and fail before the next charge. Disable evaluation caching for this baseline.

Distinguish numeric overflow and fuel exhaustion. Invalid syntax or IDs are implementation errors. If a tuple fails, record its input and reason, leave the definition ungrouped and continue with the next definition. Keep all definitions in the archive.

Visit functions in ID order. For each function of arity n, evaluate tuples in {0,…,M}^n, with M inclusive and last coordinate varying fastest. Group completed definitions by the pair (arity, full output vector). Use vector equality even when a hash index accelerates lookup. Start a fresh index per grid. The group ID is its first function ID. Retain all members. Count a group as new only on the first encounter.

### Comparing grids

Use separate runs with M=1, 2 and 5. Join definitions by ID after checking that their costs, arities and syntax agree. For each consecutive pair of grids, restrict both partitions to the same definitions that completed on both grids. Report exclusions. Every larger-grid group must lie inside one smaller-grid group, since the smaller set of inputs is contained in the larger one.

For each nonempty smaller-grid group, count the distinct larger-grid group IDs among its members. Report the histogram of these counts. A group with j children contributes one split if j > 1 and adds j−1 groups. Group IDs alone cannot tell you which members moved.

### Composition and dependence

Compute these diagnostics after generation for A=2 and K=6. Use the complete M=2 run and cross-check the group results at M=5. Keep the diagnostics in the integration tests and report. They need no extra CLI outputs.

- **Calls.** Count definitions containing at least one call anywhere in their own body, base or step. Count each definition once. Report the number of groups whose first member contains a call and, separately, the number with no call-free member at any cost through six. The latter measures the additional behaviors made available by composition at this bound.
- **Accumulator dependence.** Count recursive definitions whose step can change value when only the prior result changes. Evaluate the step separately with prefix and index all zero and prior result first 0, then 1. Section 7 shows why this test suffices here. A step that returns the prior result unchanged counts. A call that discards it does not. This measures the step as a function, even if a particular base makes some states unreachable.
- **Ignored inputs.** Count definitions with at least one argument whose variation never changes the output while all other inputs are fixed. For each coordinate, compare every output on the M=2 grid with the output after replacing that coordinate by zero. Count a definition once even if it ignores several inputs. Section 7 justifies extending this check to all natural inputs.

## 5. Command line, resource limits and output

~~~sh
cargo fmt --check
cargo test --offline
cargo run --release --offline --bin experiment01 -- --sample-max 1 --out run-small
cargo run --release --offline --bin experiment01 -- --sample-max 2 --out run-middle
cargo run --release --offline --bin experiment01 -- --out run-default
cargo run --release --offline --bin experiment01 -- --out run-repeat
~~~

| Flag | Default | Allowed values |
|---|---:|---|
| --max-cost | 6 | 1–10 |
| --max-arity | 2 | 1–4 |
| --sample-max | 5 | 0–15 |
| --fuel | 10000 | Positive u64 |
| --max-nodes | 1000000 | Positive bound on combined distinct expressions and definitions |
| --max-observation-bytes | 268435456 | Positive u64 bound on the estimated output-vector bytes per run |
| --out | Required | New output directory |

Support `--help`. Reject invalid options and existing output directories with a diagnostic and nonzero exit. Use checked size arithmetic. Enforce the node cap during generation.

After enumeration and before allocating observations, let N[n] be the number of definitions of arity n. Use the following conservative estimate in bytes.

~~~text
8 × sum over n of (N[n] × (M+1)^n)
~~~

This budgets one full u64 vector per definition, even if some later share a group. Allow an exact fit. Reject a larger estimate and report the estimate and limit. The default run requires 57,984 bytes by this rule. A single arity-four vector at M=15 takes 524,288 bytes. The limit covers vector payloads only. Keep a single copy of each retained vector and stream TSV output to avoid additional large buffers. Arenas, indexes and allocator overhead still consume memory.

If size arithmetic overflows, a resource cap would be exceeded or output fails, exit nonzero with an incomplete-run diagnostic. Write the empty `COMPLETE` marker only after all other files flush successfully. Per-definition overflow or fuel exhaustion is a recorded observation and permits a completed run.

Write UTF-8 TSV with headers, LF line endings and no timestamps. Use decimal integers, single spaces inside expressions, comma-separated vectors, empty fields when inapplicable and statuses ok, overflow or fuel_exhausted. Send timing to stderr.

| File | Ordered columns or contents |
|---|---|
| config.tsv | key, value for effective options except output path, plus format and cost-model versions |
| functions.tsv | id, cost, arity, definition, status, group, failed_input |
| groups.tsv | group, arity, first_cost, member_count, outputs |
| summary.tsv | cost, arity, direct, recursive, complete, new_groups, repeat_members, overflow, fuel_exhausted |
| COMPLETE | Empty success marker |

Order configuration by key, functions and groups by numeric ID, and summary by cost then arity including empty layers. In every summary row check that direct + recursive = complete + overflow + fuel_exhausted and complete = new_groups + repeat_members.

## 6. Recommended Rust architecture

~~~rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExprId(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FuncId(u32);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Expr {
    Zero,
    Succ(ExprId),
    Var(u16),
    Call(FuncId, Box<[ExprId]>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Definition {
    Direct { arity: u16, body: ExprId },
    Recursive { arity: u16, base: ExprId, step: ExprId },
}
~~~

Store expressions and functions in separate Vec arenas. Use HashMap indexes keyed by structural value to intern each distinct node once. Use zero-based insertion positions for IDs. Never derive order from hash iteration. Validate IDs, call arities, positive definition arities and variable scopes before inserting definitions. Check integer conversions.

Cache cost and minimum required scope width separately from node identity. The width of zero is 0, the width of variable j is j+1 and the width of a compound expression is the maximum of its children. A call only needs the scope of its argument expressions. Its callee has a separate environment. Reuse the same node in all scopes wide enough to contain it.

Maintain E[w,k] and, if useful, ordered buckets D[n,k] of function IDs by arity and cost. Keep the evaluator and observer separate from enumeration. Equivalent internal layouts must preserve structural identity, node accounting, order, costs and outputs.

Use Cargo.toml, Cargo.lock, src/lib.rs, src/arena.rs, src/enumerate.rs, src/eval.rs, src/report.rs, experiments/experiment01/main.rs and tests/experiment.rs, or equivalent modules. Keep the CLI thin. Retain an immutable representation suitable for later symbolic evaluation and equations.

## 7. Independent checks and predictions

These are regression targets from mathematical analysis and a separate Python enumeration. Record the Rust results independently. Never feed these targets back into generation.

### Minimum cost and a misleading match

A binary direct definition costing less than four has at most two units left for its body. It can return only zero, a projection or the successor of one of these. Its output on (2,2) is at most 3. A recursive definition costing less than four has a unit-cost base and step. On (2,2) it starts at 0 or 2 and each step returns zero, the fixed input, the index or the prior result. Its output is at most 2. Neither form can produce the required sum 4.

At cost four, compare these definitions in emission order.

~~~lisp
(rec 2 $0 (s $0))
(rec 2 $0 (s $2))
~~~

The first returns x at y=0 and x+1 for every positive y. The second satisfies f(x,0) = x and f(x,S(y)) = S(f(x,y)), the defining recurrence for addition. This proves the upper bound and hence the exact minimum cost of four.

Both match addition on the entire M=1 grid. At (1,2) the first returns 2 and the second returns 3. Keeping only the first member of the smaller group would discard the genuine addition witness. Also check the unary split between identity and `(rec 1 0 (s 0))`, which return 2 and 1 respectively at input 2.

### Why the grid through 2 suffices at A=2, K=6

Partition each arity's input space according to which coordinates are zero and which are positive. On each region, every definition in this search is affine, meaning a constant plus a linear combination of the positive coordinates. To see this, first bound the possible calls.

1. A call costs at least four. A direct body costs at most five. Any call to a cost-two definition returns zero or a projection of its arguments. Simplifying such calls leaves a constant or a variable followed by successors. No call can be nested inside another at this bound.
2. The only remaining call in a direct body must consume the full five units and call a cost-three unary definition on zero or a variable. A cost-three unary direct definition computes 1 or successor. A cost-three unary recursion starts at zero and its step is zero, index or prior result, so it computes zero or truncated predecessor. Predecessor is zero at zero and t−1 for positive t. Each case is affine on the stated regions.
3. In a recursion the base and step each cost at most four. Their only possible calls are to cost-two unary definitions, which simplify to zero or the argument. Thus the base B is a constant or x plus a constant, and the step has one of the forms below. Here x is the fixed input, i the index, r the prior result and c a nonnegative integer. Omit the x cases for unary recursion.

| Step | Result after y > 0 iterations |
|---|---|
| c | c |
| x + c | x + c |
| i + c | y − 1 + c |
| r + c | B + cy |

At y=0 the result is B. All cases are affine on each region. Only the final step form depends on r, which explains the two evaluations used in section 4.

Within a region, set every positive coordinate to 1. Raise each in turn to 2, holding the others fixed. Subtract the initial output from the new output to obtain that coordinate's coefficient. Together these values determine the affine function throughout that region, including the all-zero case where only one value is needed. The grid through 2 contains all these points. The same reasoning applies when an argument is fixed to zero, justifying the ignored-input test.

Thus complete and correct evaluation on M=2 separates all mathematically distinct functions **within these bounds**. Combined with exhaustive enumeration, a count of 108 groups then establishes exactly 108 functions, counting arity as part of identity. Stability across larger samples alone would give no such guarantee. Do not assume this proof carries over to larger costs or changed call prices.

### Predicted counts

| Cost | Direct | Recursive | Total | Cumulative | With calls | New M=1 | New M=2 | New M=5 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 5 | 0 | 5 | 5 | 0 | 5 | 5 | 5 |
| 3 | 5 | 11 | 16 | 21 | 0 | 7 | 10 | 10 |
| 4 | 5 | 22 | 27 | 48 | 0 | 13 | 20 | 20 |
| 5 | 15 | 33 | 48 | 96 | 10 | 18 | 30 | 30 |
| 6 | 89 | 88 | 177 | 273 | 128 | 26 | 43 | 43 |
| **Total** | **119** | **154** | **273** | **273** | **138** | **69** | **108** | **108** |

At cost 3 the recursive count is 1×3 + 2×4. At cost 5 the direct count includes ten calls to the two cost-two unary definitions. With default fuel expect all 86 unary and 187 binary definitions to complete on all three grids.

| Grid change | One child | Two children | Three children | Groups that split | Additional groups |
|---|---:|---:|---:|---:|---:|
| M=1 to M=2 | 35 | 29 | 5 | 34 | 39 |
| M=2 to M=5 | 108 | 0 | 0 | 0 | 0 |

At M=2 and M=5 expect 29 unary and 79 binary groups. The 135 call-free definitions cover 107 groups. One group first appears through a call and remains without a call-free member. It computes the truncated predecessor of the first input of a binary function, ignoring the second. Expect 39 recursive definitions with accumulator-dependent steps and 176 definitions that ignore at least one argument. The diagnostics overlap.

## 8. Acceptance tests and deliverables

1. **Arena and printer.** Test interning, scope reuse, zero-width bases, bad variable positions, unknown callees, wrong argument counts, rejected zero-arity definitions and canonical output for every constructor.
2. **Evaluator.** Build the example definitions manually in tests. Check zero iterations, index versus accumulator, nested calls, swapped arguments, checked overflow and exact fuel limits. Direct identity requires two units. A huge recursion count and a small budget must terminate promptly.
3. **Enumerator.** Verify every row of the count table, ordered positive splits, repeated arguments, bucket uniqueness and legal dependency order. Generate a call with reversed arguments and verify its behavior using an asymmetric test function.
4. **Observation.** Verify the three sets of per-cost counts, both refinement histograms, both split examples and the diagnostics in section 4. Confirm that incomplete evaluations have no group. Check that changing the grid or fuel leaves syntax, costs and IDs unchanged.
5. **Independent identification.** Complete generation before computing reference outputs. Use host addition in integration tests only. Verify that the two cost-four matches on M=1 appear in the order shown, and that only the second matches through cost six on M=2 and M=5. Require the exact recurrence, no incomplete cheaper candidates and predecessor at cost three. Avoid hard-coded IDs.
6. **Resource limits and reproducibility.** Check invalid options and existing output directories. Verify that an insufficient node cap or observation budget leaves no completion marker in a fresh run. Test the default grid with 57,984 observation bytes and with one byte less. Run all commands in section 5 and compare every file in run-default and run-repeat byte for byte.

Include README.md with commands, semantics, the cost model, resource limits and the inductive completeness argument. Everything except the commands now lives in [section 9](#9-reference). Include REPORT.md with the toolchain version, measured layer counts, group refinement, composition and dependence statistics, failures, first witnesses and split examples. Give the minimum-cost argument and the bounded grid proof. Distinguish predictions, measurements and mathematical conclusions. Exclude target and generated run directories from version control.

Defer proof search, Lean export, anti-unification, semantic pruning, adaptive function promotion, parsing and parallel execution. The proofs in this report are supplied by the observer.

## 9. Reference

### Command-line options

| Option | Default | Range or meaning |
|---|---:|---|
| `--out` | required | New directory |
| `--max-cost` | 6 | 1–10, inclusive |
| `--max-arity` | 2 | 1–4, inclusive |
| `--sample-max` | 5 | 0–15, inclusive |
| `--fuel` | 10000 | Positive u64 budget per input |
| `--max-nodes` | 1000000 | Positive limit on distinct expressions and definitions combined |
| `--max-observation-bytes` | 268435456 | Positive u64 limit on estimated vector bytes |

Run `cargo run --offline --bin experiment01 -- --help` for the command summary.

### Language and cost

All arguments and results denote natural numbers. In a scope of width w, variables run from `$0` through `$(w−1)` in positional order. Only closed expressions are valid at width zero. Function IDs are zero-based insertion positions.

| Syntax | Meaning | Cost |
|---|---|---|
| `0`, `$j` | Zero, argument j | 1 |
| `(s e)` | Successor | 1 + cost of e |
| `(f7 e0 e1)` | Example call to earlier binary function 7 | 1 + full definition cost of f7 + both argument costs |
| `(def n body)` | Direct definition of arity n | 1 + body cost |
| `(rec n base step)` | Iterate on the final input | 1 + base and step costs |

For recursion, split the arguments into prefix p and count y. Evaluate the base on p. For each index i from 0 through y−1, evaluate the step on p followed by i and the previous result. At y=0 the base result is returned directly. For example, `(rec 2 $0 (s $2))` starts with the first input and increments it once per iteration.

Interning shares identical syntax in memory. Every occurrence still contributes its full cost. Calls charge the callee even if it ignores an argument.

### Enumeration and completeness

[Generation](../src/enumerate.rs) uses cost, arity and a node limit. It finishes before [observation](../src/observe.rs) starts. Neither sample outputs nor human labels can affect the search.

At each cost k, visit arities in increasing order. Emit direct bodies first, then recursive pairs in increasing base cost, base order and step order. Unless k is the final cost, populate the expression buckets of cost k for widths zero through maximum arity plus one. Within each width, cost one contains zero followed by the available variables. Higher costs visit successors first, then callees in ID order. Argument costs are positive ordered splits in lexicographic order. The rightmost argument varies fastest, with repetition allowed.

**Completeness follows by induction on cost.** The cost-one buckets contain exactly the legal leaves and no definition costs one. Assume all smaller buckets are complete. A direct definition has a smaller body in the arity's scope. A recursion has a unique positive split of k−1 into base and step costs in scopes n−1 and n+1. Both loops therefore visit every legal definition of cost k. For expressions, a successor has a child of cost k−1. A call has a cheaper callee and a unique ordered split of the remaining cost among its arguments. The Cartesian product visits every legal argument tuple. Constructor, arity, children and callee determine a unique tree, so there are no duplicates within a bucket. The final definition layer needs only earlier expression buckets. This argument applies to runs that finish within the resource limits.

### Interpreting the results

Each run writes UTF-8 TSV files with LF endings. Timing goes to stderr. Read a run only when the empty `COMPLETE` marker exists.

| File | Contents |
|---|---|
| `config.tsv` | Effective settings and format and cost-model versions |
| `functions.tsv` | Ordered definitions with cost, arity, status, group or first failing input |
| `groups.tsv` | First member ID, arity, first cost, membership count and comma-separated outputs |
| `summary.tsv` | Counts by cost and arity, including empty layers |

For every arity n, evaluate all tuples from 0 through M in each position, last position fastest. Two completed definitions share a group exactly when arity and full output vectors agree. A group's ID is its first member's function ID. Compare grids by joining function rows by ID and confirming the syntax, cost and arity agree. Keep only members complete on both grids. The [observer tests](../tests/experiment.rs) check the splits and independently identify witnesses after generation.

The evaluator uses checked u64 successor, left-to-right call arguments and iterative recursion. It charges one unit for each definition entry, expression visit and loop iteration. Calls share the remaining fuel. Each new top-level tuple gets fresh fuel. No evaluations are cached. A first failure records `overflow` or `fuel_exhausted` and leaves the function ungrouped. A completed run may contain such failures.

The node cap applies during enumeration. Before sampling, the vector budget charges 8 × (M+1)ⁿ bytes per definition of arity n, including potential duplicates. The default run needs 57,984 bytes by this estimate. The cap excludes arenas, hash tables and other bookkeeping. Large searches can still need substantial time and memory. Exceeding either cap aborts the run without a completion marker.
