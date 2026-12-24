#!/bin/sh
# Reproduce the published protocols in a new directory on each invocation.
set -eu
cd "$(dirname "$0")/.."

rustc --version
cargo --version
cargo fmt --check
cargo test --locked --offline --all-targets

root=$(mktemp -d ./run-repro.XXXXXX)
printf 'Writing results to %s\n' "$root"

run_suite() {
    dest=$1
    mkdir "$dest"
    cargo run --locked --release --offline --bin experiment01 -- --sample-max 1 --out "$dest/run-small"
    cargo run --locked --release --offline --bin experiment01 -- --sample-max 2 --out "$dest/run-middle"
    cargo run --locked --release --offline --bin experiment01 -- --out "$dest/run-default"
    cargo run --locked --release --offline --bin experiment01 -- --max-cost 10 --out "$dest/run-02-baseline"
    cargo run --locked --release --offline --bin experiment02 -- "$dest/run-02"
    cargo run --locked --release --offline --bin experiment03 -- "$dest/run-03"
    for run in run-small run-middle run-default run-02-baseline run-02 run-03 run-03/pilot run-03/main
    do
        if [ ! -f "$dest/$run/COMPLETE" ]; then
            printf 'Missing completion marker in %s/%s\n' "$dest" "$run" >&2
            exit 1
        fi
    done
}

check_rows() {
    actual=$(awk 'END { print NR - 1 }' "$root/first/$1")
    if [ "$actual" != "$2" ]; then
        printf '%s expected %s data rows, found %s\n' "$1" "$2" "$actual" >&2
        exit 1
    fi
}

run_suite "$root/first"
run_suite "$root/repeat"
diff -r "$root/first" "$root/repeat"

# Determinism alone would miss a repeatable change in the search.
check_rows run-small/groups.tsv 69
check_rows run-middle/groups.tsv 108
check_rows run-default/functions.tsv 273
check_rows run-default/groups.tsv 108
check_rows run-02-baseline/functions.tsv 52755
check_rows run-02/trials.tsv 36
check_rows run-02/followup.tsv 19087
check_rows run-03/pilot/terms.tsv 308
check_rows run-03/pilot/proof_queue.tsv 327
check_rows run-03/main/terms.tsv 9492
check_rows run-03/main/candidates.tsv 139634
check_rows run-03/main/proof_queue.tsv 1250

printf 'Both runs match. Verified baseline counts in %s/first\n' "$root"
