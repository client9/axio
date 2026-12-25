#!/bin/sh
# Replay a saved Experiment 06 version 4 suite B run and check its counts.
# A full run takes about seven minutes, so reproduce.sh does not include it.
set -eu
if [ "$#" -ne 2 ]; then
    printf 'usage: %s RUN05 SUITE_B\n' "$0" >&2
    exit 2
fi
root=$(dirname "$0")/..
cargo run --manifest-path "$root/Cargo.toml" --locked --release --offline --bin experiment06v4 -- --replay suite-b "$1" "$2" > /dev/null

expect() {
    if [ "$2" != "$3" ]; then
        printf '%s: expected %s, found %s\n' "$1" "$3" "$2" >&2
        exit 1
    fi
}
expect 'checked equations' "$(awk 'END { print NR - 1 }' "$2/theorems.tsv")" 17243
expect 'budget' "$(awk -F '\t' '$6 == "true" { print $1 }' "$2/budget.tsv")" 2000000
expect 'verdict' "$(awk -F '\t' '$1 == "verdict" { print $2 }' "$2/decision.tsv")" helps
expect 'failed conditions' "$(awk -F '\t' '$2 == "false" { print $1 }' "$2/decision.tsv")" ''
expect 'learned median, doubled' "$(awk -F '\t' '$1 == "learned" && $2 == 100 { print $5 }' "$2/groups.tsv")" 7150
expect 'random median, doubled' "$(awk -F '\t' '$1 == "random" && $2 == 100 { print $5 }' "$2/groups.tsv")" 4295
expect 'frequent median, doubled' "$(awk -F '\t' '$1 == "frequent" && $2 == 100 { print $5 }' "$2/groups.tsv")" 7108
printf 'Replayed and checked %s\n' "$2"
