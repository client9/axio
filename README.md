# Axio

Axio exhaustively enumerates small primitive recursive functions and observes them on finite input grids. [Experiment 01](docs/experiment-01.md) asks what the chosen grammar and costs make reachable. The [report](REPORT.md) explains why the 273 generated definitions represent exactly 108 functions at the default bounds.

The [research roadmap](docs/ROADMAP.md) connects function discovery to [equation discovery](docs/experiment-03.md), proofs, abstraction and guided search.

**Status:** Experiments 01–05 are complete, including 04b. [Experiment 06](docs/experiment-06.md) ran suite A, which was [uninformative](docs/experiment-06-results.md): a stop check failed before any proof search. [Version 2](docs/experiment-06-v2.md) ended suite A as [inconclusive](docs/experiment-06-v2-results.md) because the shared proof stage ran out of budget. [Version 3](docs/experiment-06-v3.md) completed suite A, where [learned shapes did not meet the decision rule](docs/experiment-06-v3-results.md). [Version 4](docs/experiment-06-v4.md) ran the one test on suite B, where [learned shapes met the decision rule](docs/experiment-06-v4-results.md). They clearly beat random shapes but barely beat common ones, and the result has not been replicated. [Experiment 07](docs/experiment-07.md) let Axio keep its own building blocks for six rounds. [Every automatic rule stalled](docs/experiment-07-results.md) at basic arithmetic, while hand-picked blocks went further. [Version 2](docs/experiment-07-v2.md) tried each candidate before keeping it and [stalled as well](docs/experiment-07-v2-results.md). [Experiment 08](docs/experiment-08.md) stopped building on repeats and [got further](docs/experiment-08-results.md): 7 landmarks against 1 for the same effort. [Experiment 09](docs/experiment-09.md) kept building blocks on that search. [Random blocks did not help](docs/experiment-09-results.md), while hand-picked ones reached 9.

The shared Rust library lives in [src/](src/). Each directory in [experiments/](experiments/) contains one executable registered in [Cargo.toml](Cargo.toml). Select it with `--bin experiment01`, `--bin experiment02`, `--bin experiment03`, `--bin experiment04`, `--bin experiment05`, `--bin experiment06`, `--bin experiment06v2`, `--bin experiment06v3`, `--bin experiment06v4`, `--bin experiment07` or `--bin experiment07v2`. Plain `cargo run` defaults to Experiment 01.

## Reproduce all completed experiments

From the repository root with stable Rust, Cargo and rustfmt installed, run

```sh
sh scripts/reproduce.sh
```

The script checks formatting, runs all tests offline, reproduces Experiments 01–05 including 04b and suite A of both Experiment 06 versions twice, replays the proofs, compares the files and checks baseline counts and observer independence. It uses a fresh ignored `run-repro.XXXXXX/` directory each time. Under the printed `first/` path, open `run-02/discoveries.md` and `run-03/main/discoveries.md`. The `repeat/` tree holds the comparison run.

For individual runs below, change an output name if it already exists. Experiments 01–03 run independently. Experiment 04 uses a completed Experiment 03 directory. Experiment 05 uses the frozen Experiment 04 archive. The sections below follow that order, so the commands work from top to bottom in a clean checkout.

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

See the [language, options and output reference](docs/experiment-01.md#9-reference) for details.

## Experiment 02 — Reusing discoveries

The [search log guide and results](docs/experiment-02.md) trace how the system constructed multiplication, squares, factorials and powers. Run the following command with a fresh output directory.

```sh
cargo run --release --offline --bin experiment02 -- run-02
```

Open `run-02/discoveries.md` for the chronological index and `run-02/followup.tsv` for every construction in the second round. The `search/` subdirectory contains the full-cost and single-discount trials. Use `cargo test --offline --all-targets` to include the policy tests.

## Experiment 03 — Discovering equations

[Results and log guide](docs/experiment-03-results.md) · [Search protocol](docs/experiment-03.md)

```sh
cargo run --release --offline --bin experiment03 -- run-03
cargo run --release --offline --bin experiment03 -- --pair main 49 1
```

Use a fresh directory for the first command. Open `run-03/main/discoveries.md` and `run-03/pilot/discoveries.md` for ranked equations and counterexamples. The second command independently replays a proposed equation using two term IDs. The proof queues contain finite-grid conjectures.

## Experiment 04 — Proving conjectures

[Results and proof walkthrough](docs/experiment-04-results.md) · [Protocol and certificate format](docs/experiment-04.md)

```sh
cargo run --release --offline --bin experiment04 -- run-03 run-04
cargo run --release --offline --bin experiment04 -- --replay run-04
```

The first command validates both source queues and creates a new output directory. Open `run-04/pilot/index.md` and `run-04/main/index.md` for the three proof searches, their costs and the proof traces. The second command checks the saved proofs in order using only the Experiment 04 archive.

## Experiments 04b and 05 — Auxiliary lemmas and abstractions

[Results](docs/experiment-05-results.md) · [Auxiliary lemma protocol and results](docs/experiment-04b.md) · [Extraction and transfer protocol](docs/experiment-05.md)

```sh
cargo run --locked --release --offline --bin experiment05 -- run-04 run-05
cargo run --locked --release --offline --bin experiment05 -- --replay run-04 run-05
```

The driver checks the frozen inputs, measures abstraction on the original main reuse proofs, runs both 04b retries and repeats the measurement. Open `run-05/index.md`, `run-05/comparison.tsv` and `run-05/04b/augmented/open.tsv`. The second command checks the saved proofs and regenerates the analysis without a new proof search.
