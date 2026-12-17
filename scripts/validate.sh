#!/usr/bin/env bash
# Run only on the default branch with GitHub Actions write permission.
set -euo pipefail
test "${GITHUB_ACTIONS:-}" = true
test "$GITHUB_REF" = refs/heads/main
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
commit_updates() {
    git add -- web/ledger web/data/live.json web/data/index.json
    if ! git diff --cached --quiet; then
        if ! git diff --cached --quiet --diff-filter=MD -- web/ledger; then
            echo "Refusing changes to recorded history" >&2
            exit 1
        fi
        git commit -m "$1"
        git push origin HEAD:main
    fi
}
cargo build --locked --release --bin validate
if [ "${1:-}" = issue ]; then
    target/release/validate issue
    commit_updates "Freeze station forecasts and GFS references"
fi
target/release/validate seal
target/release/validate verify
commit_updates "Append observations and update paired scores"
