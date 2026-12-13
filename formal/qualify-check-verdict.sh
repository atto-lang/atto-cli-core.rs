#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

z3 -smt2 check-verdict-v1.smt2 > "$work/reference"
diff -u check-verdict-v1.expected "$work/reference"

# Mutations must produce counterexamples, not merely solver failures.
sed 's/(ite e 1 0)/0/' check-verdict-v1.smt2 > "$work/mask-error.smt2"
sed 's/(>= a b)/(<= a b)/' check-verdict-v1.smt2 > "$work/min-join.smt2"
for mutant in mask-error min-join; do
    z3 -smt2 "$work/$mutant.smt2" > "$work/$mutant"
    test "$(wc -l < "$work/$mutant")" -eq 15
    awk 'NR <= 11 && $0 == "sat" { found=1 } END { exit !found }' "$work/$mutant"
done
printf 'Reference proof and two mutation controls passed\n'
