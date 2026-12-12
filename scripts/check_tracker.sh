#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.."
status=0

cargo test -p verdicred -- --list 2>/dev/null | grep ': test$' | sed 's/: test$//' | sort -u >/tmp/all_tests.txt

# 1. Every active requirement is done and names a test that exists
while IFS='|' read -r _ req _ _ tests st _; do
    req=$(echo "$req" | xargs)
    st=$(echo "$st" | xargs)
    [[ "$req" =~ ^REQ-[0-9]+$ ]] || continue
    [[ "$st" == retired ]] && continue
    [[ "$st" == done ]] || {
        echo "NOT DONE: $req ($st)"
        status=1
    }
    names=$(echo "$tests" | grep -oE '(req_|fuzz_)[a-z0-9_]+' | sort -u)
    [[ -n "$names" ]] || {
        echo "NO TEST NAMED: $req"
        status=1
        continue
    }
    for n in $names; do
        grep -qx "$n" /tmp/all_tests.txt || {
            echo "MISSING TEST: $req -> $n"
            status=1
        }
    done
done <docs/tracker.md

# 2. Every req_ test belongs to a requirement in the tracker
for n in $(grep -E '^req_[0-9]+' /tmp/all_tests.txt); do
    num=$(echo "$n" | sed -E 's/^req_([0-9]+).*/\1/')
    grep -q "| REQ-$num |" docs/tracker.md || {
        echo "TEST WITHOUT REQUIREMENT: $n"
        status=1
    }
done

[[ $status -eq 0 ]] && echo "tracker OK"
exit $status
