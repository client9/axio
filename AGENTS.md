# Axio session guide

Axio explores what a machine can reconstruct from a small mathematical language without human-supplied targets. Start with [the project context](docs/CONTEXT.md) and [the roadmap](docs/ROADMAP.md). The roadmap tracks completed work and proposed next steps. Check `git status --short -uall` before editing. A working tree may include experiments that have not yet been committed.

## Reproduce the baseline

From the repository root, run `sh scripts/reproduce.sh` to verify Experiments 01–05 including 04b, and suite A of both Experiment 06 versions. It uses stable Rust, Cargo, rustfmt and standard shell tools. It runs offline, checks formatting, tests all targets, runs each configuration twice in fresh directories, compares all outputs and verifies key counts. It prints the output path, a new `run-repro.XXXXXX/` directory containing `first/` and `repeat/`. Existing runs are left intact.

For a quick code check, use `cargo fmt --check` and `cargo test --locked --offline --all-targets`. With Clippy installed, use `cargo clippy --locked --offline --all-targets -- -D warnings`.

| Experiment | Entry point | Protocol and recorded results |
|---|---|---|
| 01 · Enumerate functions | `experiments/experiment01/main.rs` | [Protocol](docs/experiment-01.md), [report](REPORT.md) |
| 02 · Select reusable functions | `experiments/experiment02/main.rs` | [Protocol and results](docs/experiment-02.md) |
| 03 · Discover equations | `experiments/experiment03/main.rs` | [Protocol](docs/experiment-03.md), [report](docs/experiment-03-results.md) |
| 04 · Prove conjectures | `experiments/experiment04/main.rs` | [Protocol](docs/experiment-04.md), [report](docs/experiment-04-results.md) |
| 04b and 05 · Generate lemmas and extract abstractions | `experiments/experiment05/main.rs` | [04b](docs/experiment-04b.md), [protocol](docs/experiment-05.md), [report](docs/experiment-05-results.md) |
| 06 · Guide search (frozen) | `experiments/experiment06/main.rs` | [Protocol](docs/experiment-06.md), [report](docs/experiment-06-results.md) |
| 07 · Climb or stall (frozen) | `experiments/experiment07/main.rs` | [Protocol](docs/experiment-07.md), [report](docs/experiment-07-results.md) |

The [README](README.md) gives individual commands. Each executable expects a new output directory. Generated `run-*/` directories and `target/` are ignored. A clean checkout can regenerate the experiments using only the sources. Experiment 03 reconstructs its vocabulary through `src/vocabulary.rs` without reading earlier logs.

## Continue the work

Experiment 04 is frozen by `experiments/experiment05/frozen-04.tsv`. Experiment 05 runs the 04b extension between baseline and extended measurements. When asked to continue from the current milestone, read [the results](docs/experiment-05-results.md) and [Experiment 06](docs/experiment-06.md). Experiment 06 v1 is frozen. Suite A was [uninformative](docs/experiment-06-results.md). [Version 2](docs/experiment-06-v2.md) is implemented in `experiments/experiment06v2/main.rs` and frozen. Its suite A run was [inconclusive](docs/experiment-06-v2-results.md) because the shared stage ran out of budget. [Version 3](docs/experiment-06-v3.md) is implemented in `experiments/experiment06v3/main.rs` and frozen. On suite A, learned shapes [did not meet the decision rule](docs/experiment-06-v3-results.md). Check a saved run with `sh scripts/check-06v3.sh RUN05 SUITE_A`. [Version 4](docs/experiment-06-v4.md) is implemented in `experiments/experiment06v4/main.rs` and frozen. On suite B, learned shapes [met the decision rule](docs/experiment-06-v4-results.md), with a very small lead over common shapes. Check a saved run with `sh scripts/check-06v4.sh RUN05 SUITE_B`. Both suites are now used, so replication needs new operations and a new protocol. [Experiment 07](docs/experiment-07.md) is frozen and complete. Loops that keep their own building blocks [stalled under every automatic rule](docs/experiment-07-results.md), while hand-picked blocks climbed. Any change needs a new version. [Version 2](docs/experiment-07-v2.md) is implemented in `experiments/experiment07v2/main.rs`, frozen and complete. Keeping functions that bring costly ones within reach [stalled as well](docs/experiment-07-v2-results.md). An [exploratory study](docs/experiment-07-study.md) of 18 measures found none ready to test. The second language described in its protocol is unused. Do not search it at full size before a frozen protocol calls for it. The optional seven-node extension of 03 remains open.

- For Experiment 06, follow the freeze order in its protocol. Develop and calibrate on the old operations only. Commit the protocol, code, settings and input checksums before opening a suite. Do not print or inspect suite operations, terms, pools or results earlier, including in ad hoc scripts. Both suites have been opened. Do not change the settings or conditions of a finished version, and treat further analysis of either suite as exploratory.
- `first/` below means that directory inside a `run-repro.XXXXXX/` whose reproduction finished successfully. Under `first/run-03/`, keep `pilot/` and `main/` independent. Check the root and both subdirectory `COMPLETE` markers. Read the [input contract](docs/experiment-04.md#input-and-trust-boundary) before using either queue. Replay `first/run-04/` before using checked theorems and keep each arm’s dependencies with its definitions.
- Keep discovery separate from interpretation. Names, observer examples, familiar laws and post-run matches must stay out of generation, ranking, promotion and proof search. Preserve failures and unknowns. Sample agreement alone cannot establish a theorem.
- Preserve the offline, standard-library-only Rust implementation, deterministic ordering, explicit resource limits and replayable logs. Keep changes to a published protocol identifiable so earlier results can still be reproduced.
- When an experiment changes, update its protocol, results, reproduction checks and roadmap together. Distinguish predictions, measured results and proposed work. Check that new source and documentation files are included when preparing a commit. Generated runs stay local.
