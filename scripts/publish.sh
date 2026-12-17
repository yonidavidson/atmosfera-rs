#!/usr/bin/env bash
# One-time publication from a complete source bundle with authenticated GitHub CLI.
set -euo pipefail
cd "$(dirname "$0")/.."
repo=yonidavidson/atmosfera-rs
test "$(gh api user --jq .login)" = yonidavidson
if gh repo view "$repo" >/dev/null 2>&1; then
  echo 'The destination already exists. Refusing to overwrite a repository.' >&2
  exit 1
fi
cargo test --locked
sha256sum -c docs/archive.sha256
if [ ! -d .git ]; then
  git init -b main
  git add --all
  git commit -m "Release the ATMOSFERA-RS browser laboratory"
fi
test -z "$(git status --porcelain)"
test "$(git branch --show-current)" = main
gh repo create "$repo" --public --description "Predict the weather. Watch reality disagree. A local Rust and WebAssembly weather laboratory." --homepage "https://yonidavidson.github.io/atmosfera-rs/" --source=. --remote=origin
git push -u origin main
gh api -X POST "repos/$repo/pages" -f build_type=workflow
git rev-parse v0.1.0 >/dev/null 2>&1 || git tag -a v0.1.0 -m "First public laboratory"
git push origin v0.1.0
