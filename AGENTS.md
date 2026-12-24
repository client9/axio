# Axio session guide

Axio explores what a machine can reconstruct from a small mathematical language without human-supplied targets. Start with [the project context](docs/CONTEXT.md) and [the roadmap](docs/ROADMAP.md). The roadmap tracks completed work and proposed next steps. Check `git status --short -uall` before editing. A working tree may include experiments that have not yet been committed.

## Reproduce the baseline

From the repository root, run `sh scripts/reproduce.sh` to verify Experiments 01–03. It uses stable Rust, Cargo, rustfmt and standard shell tools. It runs offline, checks formatting, tests all targets, runs each configuration twice in fresh directories, compares all outputs and verifies key counts. It prints the output path. Existing runs are left intact.

For a quick code check, use `cargo fmt --check` and `cargo test --locked --offline --all-targets`. Plain `cargo test` skips tests in the experiment examples. With Clippy installed, use `cargo clippy --locked --offline --all-targets -- -D warnings`.

| Experiment | Entry point | Protocol and recorded results |
|---|---|---|
| 01 · Enumerate functions | `src/main.rs` | [Protocol](docs/experiment-01.md), [report](REPORT.md) |
| 02 · Select reusable functions | `examples/experiment02/main.rs` | [Protocol and results](docs/experiment-02.md) |
| 03 · Discover equations | `examples/experiment03/main.rs` | [Protocol](docs/experiment-03.md), [report](docs/experiment-03-results.md) |

The [README](README.md) gives individual commands. Each executable expects a new output directory. Generated `run-*/` directories and `target/` are ignored. A clean checkout can regenerate the experiments using only the sources. Experiment 03 reconstructs its vocabulary through `src/vocabulary.rs` without reading earlier logs.

## Continue the work

When asked to continue from the current milestone, read [Experiment 04](docs/experiment-04.md) and start with its isolated proof checker and negative tests. Experiments 04–06 are proposals. The optional seven-node extension of 03 remains open.

- Under the verified `first/run-03/` directory, keep `pilot/` and `main/` independent. Check the root and both subdirectory `COMPLETE` markers. Read the [input contract](docs/experiment-04.md#input-and-trust-boundary) before using either queue.
- Keep discovery separate from interpretation. Names, observer examples, familiar laws and post-run matches must stay out of generation, ranking, promotion and proof search. Preserve failures and unknowns. Sample agreement alone cannot establish a theorem.
- Preserve the offline, standard-library-only Rust implementation, deterministic ordering, explicit resource limits and replayable logs. Keep changes to a published protocol identifiable so earlier results can still be reproduced.
- When an experiment changes, update its protocol, results, reproduction checks and roadmap together. Distinguish predictions, measured results and proposed work. Check that new source and documentation files are included when preparing a commit. Generated runs stay local.
