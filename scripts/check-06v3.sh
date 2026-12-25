#!/bin/sh
# Replay a saved Experiment 06 version 3 suite A run and check its counts.
# A full run takes about half an hour, so reproduce.sh does not include it.
set -eu
if [ "$#" -ne 2 ]; then
    printf 'usage: %s RUN05 SUITE_A\n' "$0" >&2
    exit 2
fi
root=$(dirname "$0")/..
cargo run --manifest-path "$root/Cargo.toml" --locked --release --offline --bin experiment06v3 -- --replay suite-a "$1" "$2" > /dev/null

expect() {
    if [ "$2" != "$3" ]; then
        printf '%s: expected %s, found %s\n' "$1" "$3" "$2" >&2
        exit 1
    fi
}
expect 'checked equations' "$(awk 'END { print NR - 1 }' "$2/theorems.tsv")" 20123
expect 'budget' "$(awk -F '\t' '$6 == "true" { print $1 }' "$2/budget.tsv")" 8000000
expect 'verdict' "$(awk -F '\t' '$1 == "verdict" { print $2 }' "$2/decision.tsv")" does_not_help
expect 'failed conditions' "$(awk -F '\t' '$2 == "false" { print $1 }' "$2/decision.tsv")" exceeds_random
expect 'learned median, doubled' "$(awk -F '\t' '$1 == "learned" && $2 == 100 { print $5 }' "$2/groups.tsv")" 12004
expect 'random median, doubled' "$(awk -F '\t' '$1 == "random" && $2 == 100 { print $5 }' "$2/groups.tsv")" 9956
printf 'Replayed and checked %s\n' "$2"
