# Axio

Axio exhaustively enumerates small primitive recursive functions and observes them on finite input grids. [Experiment 01](docs/experiment-01.md) asks what the chosen grammar and costs make reachable. The [report](REPORT.md) explains why the 273 generated definitions represent exactly 108 functions at the default bounds.

The [research roadmap](docs/ROADMAP.md) connects function discovery to [equation discovery](docs/experiment-03.md), proofs, abstraction and guided search.

The shared Rust library lives in [src/](src/). Each directory in [experiments/](experiments/) contains one executable registered in [Cargo.toml](Cargo.toml). Select it with `--bin experiment01`, `--bin experiment02`, `--bin experiment03`, `--bin experiment04` or `--bin experiment05`. Plain `cargo run` defaults to Experiment 01.

## Reproduce all completed experiments

From the repository root with stable Rust, Cargo and rustfmt installed, run

```sh
sh scripts/reproduce.sh
```

The script checks formatting, runs all tests offline, reproduces Experiments 01–05 including 04b twice, replays the proofs, compares the files and checks baseline counts and observer independence. It uses a fresh ignored `run-repro.XXXXXX/` directory each time. Under the printed `first/` path, open `run-02/discoveries.md` and `run-03/main/discoveries.md`. The `repeat/` tree holds the comparison run.

For individual runs below, change an output name if it already exists. Experiments 01–03 run independently. Experiment 04 uses a completed Experiment 03 directory. Experiment 05 uses the frozen Experiment 04 archive.

## Experiments 04b and 05 — Auxiliary lemmas and abstractions

[Results](docs/experiment-05-results.md) · [Auxiliary lemma protocol and results](docs/experiment-04b.md) · [Extraction and transfer protocol](docs/experiment-05.md)

```sh
cargo run --locked --release --offline --bin experiment05 -- run-04 run-05
cargo run --locked --release --offline --bin experiment05 -- --replay run-04 run-05
```

The driver checks the frozen inputs, measures abstraction on the original main reuse proofs, runs both 04b retries and repeats the measurement. Open `run-05/index.md`, `run-05/comparison.tsv` and `run-05/04b/augmented/open.tsv`. The second command checks the saved proofs and regenerates the analysis without a new proof search.

## Experiment 04 — Proving conjectures

[Results and proof walkthrough](docs/experiment-04-results.md) · [Protocol and certificate format](docs/experiment-04.md)

```sh
cargo run --release --offline --bin experiment04 -- run-03 run-04
cargo run --release --offline --bin experiment04 -- --replay run-04
```

The first command validates both source queues and creates a new output directory. Open `run-04/pilot/index.md` and `run-04/main/index.md` for the three proof searches, their costs and the proof traces. The second command checks the saved proofs in order using only the Experiment 04 archive.

## Experiment 03 — Discovering equations

[Results and log guide](docs/experiment-03-results.md) · [Search protocol](docs/experiment-03.md)

```sh
cargo run --release --offline --bin experiment03 -- run-03
cargo run --release --offline --bin experiment03 -- --pair main 49 1
```

Use a fresh directory for the first command. Open `run-03/main/discoveries.md` and `run-03/pilot/discoveries.md` for ranked equations and counterexamples. The second command independently replays a proposed equation using two term IDs. The proof queues contain finite-grid conjectures.

## Experiment 02 — Reusing discoveries

The [search log guide and results](docs/experiment-02.md) trace how the system constructed multiplication, squares, factorials and powers. Run the following command with a fresh output directory.

```sh
cargo run --release --offline --bin experiment02 -- run-02
```

Open `run-02/discoveries.md` for the chronological index and `run-02/followup.tsv` for every construction in the second round. The `search/` subdirectory contains the full-cost and single-discount trials. Use `cargo test --offline --all-targets` to include the policy tests.

## Reproduce Experiment 01

Use stable Rust with Cargo and rustfmt. The crate uses edition 2021 and only the standard library. From the project root, choose fresh output paths with existing parent directories. The CLI refuses to overwrite an existing path.

```sh
cargo fmt --check
cargo test --offline
cargo run --release --offline --bin experiment01 -- --sample-max 1 --out run-small
cargo run --release --offline --bin experiment01 -- --sample-max 2 --out run-middle
cargo run --release --offline --bin experiment01 -- --out run-default
cargo run --release --offline --bin experiment01 -- --out run-repeat
diff -r run-default run-repeat
```

The final comparison should print nothing. The CLI integration tests also compare the files byte for byte in fresh temporary directories. The program itself never invokes an external executable.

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

## Experiment 01 language and cost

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

## Enumeration and completeness

[Generation](src/enumerate.rs) uses cost, arity and a node limit. It finishes before [observation](src/observe.rs) starts. Neither sample outputs nor human labels can affect the search.

At each cost k, visit arities in increasing order. Emit direct bodies first, then recursive pairs in increasing base cost, base order and step order. Unless k is the final cost, populate the expression buckets of cost k for widths zero through maximum arity plus one. Within each width, cost one contains zero followed by the available variables. Higher costs visit successors first, then callees in ID order. Argument costs are positive ordered splits in lexicographic order. The rightmost argument varies fastest, with repetition allowed.

**Completeness follows by induction on cost.** The cost-one buckets contain exactly the legal leaves and no definition costs one. Assume all smaller buckets are complete. A direct definition has a smaller body in the arity's scope. A recursion has a unique positive split of k−1 into base and step costs in scopes n−1 and n+1. Both loops therefore visit every legal definition of cost k. For expressions, a successor has a child of cost k−1. A call has a cheaper callee and a unique ordered split of the remaining cost among its arguments. The Cartesian product visits every legal argument tuple. Constructor, arity, children and callee determine a unique tree, so there are no duplicates within a bucket. The final definition layer needs only earlier expression buckets. This argument applies to runs that finish within the resource limits.

## Interpreting Experiment 01 results

Each run writes UTF-8 TSV files with LF endings. Timing goes to stderr. Read a run only when the empty `COMPLETE` marker exists.

| File | Contents |
|---|---|
| `config.tsv` | Effective settings and format and cost-model versions |
| `functions.tsv` | Ordered definitions with cost, arity, status, group or first failing input |
| `groups.tsv` | First member ID, arity, first cost, membership count and comma-separated outputs |
| `summary.tsv` | Counts by cost and arity, including empty layers |

For every arity n, evaluate all tuples from 0 through M in each position, last position fastest. Two completed definitions share a group exactly when arity and full output vectors agree. A group's ID is its first member's function ID. Compare grids by joining function rows by ID and confirming the syntax, cost and arity agree. Keep only members complete on both grids. The [observer tests](tests/experiment.rs) check the splits and independently identify witnesses after generation.

The evaluator uses checked u64 successor, left-to-right call arguments and iterative recursion. It charges one unit for each definition entry, expression visit and loop iteration. Calls share the remaining fuel. Each new top-level tuple gets fresh fuel. No evaluations are cached. A first failure records `overflow` or `fuel_exhausted` and leaves the function ungrouped. A completed run may contain such failures.

The node cap applies during enumeration. Before sampling, the vector budget charges 8 × (M+1)ⁿ bytes per definition of arity n, including potential duplicates. The default run needs 57,984 bytes by this estimate. The cap excludes arenas, hash tables and other bookkeeping. Large searches can still need substantial time and memory. Exceeding either cap aborts the run without a completion marker.
