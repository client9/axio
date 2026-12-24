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
    cargo run --locked --release --offline --bin experiment04 -- "$dest/run-03" "$dest/run-04"
    cargo run --locked --release --offline --bin experiment04 -- --replay "$dest/run-04"
    cargo run --locked --release --offline --bin experiment05 -- "$dest/run-04" "$dest/run-05"
    cargo run --locked --release --offline --bin experiment05 -- --replay "$dest/run-04" "$dest/run-05"
    cargo run --locked --release --offline --bin experiment06 -- suite-a "$dest/run-05" "$dest/run-06a"
    cargo run --locked --release --offline --bin experiment06 -- --replay suite-a "$dest/run-05" "$dest/run-06a"
    cargo run --locked --release --offline --bin experiment06v2 -- suite-a "$dest/run-05" "$dest/run-06v2a"
    cargo run --locked --release --offline --bin experiment06v2 -- --replay suite-a "$dest/run-05" "$dest/run-06v2a"
    for run in run-small run-middle run-default run-02-baseline run-02 run-03 run-03/pilot run-03/main run-06a run-06v2a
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

check_proofs() {
    arm=run-04/$1/$2
    check_rows "$arm/theorems.tsv" "$3"
    check_rows "$arm/dependencies.tsv" "$4"
    awk -F '\t' 'NR > 1 && $2 >= $1 { exit 1 }' "$root/first/$arm/dependencies.tsv"
    awk -F '\t' -v expected="$5" 'NR > 1 { n += $3 } END { exit n != expected }' "$root/first/$arm/attempts.tsv"
}
check_proofs pilot unfold 97 0 3212
check_proofs pilot induction 194 0 11264
check_proofs pilot reuse 327 356 19206
check_proofs main unfold 311 0 16399
check_proofs main induction 405 0 85068
check_proofs main reuse 1117 1719 556180

# Experiment 05 checks the 04 manifest and replays its training proofs on import.
check_rows run-05/04b/plain/open.tsv 130
check_rows run-05/04b/augmented/goals.tsv 308
check_rows run-05/04b/augmented/open.tsv 30
check_rows run-05/04b/augmented/dependencies.tsv 544
check_rows run-05/changes.tsv 20
check_rows run-05/baseline/all/support.tsv 3662
check_rows run-05/extended/all/support.tsv 4321
awk -F '\t' 'NR > 1 {
    n[$2] += $3
    before[$2] += $4
    after[$2] += $5
} END {
    if (n["learned"] != 434 || n["control"] != 434 ||
        before["learned"] != 128 || after["learned"] != 124 ||
        before["control"] != 117 || after["control"] != 111) exit 1
}' "$root/first/run-05/comparison.tsv"

# Experiment 06 suite A stopped before any proof search.
check_rows run-06a/pool.tsv 42206
check_rows run-06a/checks.tsv 14
awk -F '\t' '$4 == "false" { n++; name = $1 } END { exit !(n == 1 && name == "overlap_schedule-ordered") }' "$root/first/run-06a/checks.tsv"
grep -q "^verdict	uninformative$" "$root/first/run-06a/decision.tsv"

# Version 2 ended in the shared stage, before any comparison between arms.
check_rows run-06v2a/shared/events.tsv 4639
check_rows run-06v2a/theorems.tsv 3916
grep -q "^verdict	inconclusive$" "$root/first/run-06v2a/decision.tsv"
awk -F '\t' 'NR > 1 && $4 != "true" { exit 1 }' "$root/first/run-06v2a/checks.tsv"

# Independently vary the observer material and all sample-derived term columns.
mkdir "$root/stripped"
for mode in pilot main
do
    src="$root/first/run-03/$mode"
    dst="$root/stripped/$mode"
    mkdir "$dst"
    cp "$src/config.tsv" "$src/vocabulary.tsv" "$src/proof_queue.tsv" "$dst/"
    awk 'BEGIN { FS = OFS = "\t" } NR > 1 { $4 = $5 = $6 = "ignored" } { print }' "$src/terms.tsv" > "$dst/terms.tsv"
    printf 'ignored\n' > "$dst/discoveries.md"
    touch "$dst/COMPLETE"
done
touch "$root/stripped/COMPLETE"
cargo run --locked --release --offline --bin experiment04 -- "$root/stripped" "$root/independent"
diff -r "$root/first/run-04" "$root/independent"

printf 'Both runs match. Verified baseline counts in %s/first\n' "$root"
