#!/usr/bin/env bash
# Checks a commit or pull request title against the convention in CLAUDE.md.
set -euo pipefail

title=${1:-}
pattern='^(feat|fix|perf|refactor|docs|test|build|ci|chore|revert)(\([a-z0-9-]+\))?!?: [^[:space:]](.*[^.[:space:]])?$'

if [[ $title =~ $pattern && ${#title} -le 100 ]]; then
  exit 0
fi

cat >&2 <<HELP
This title doesn't follow the convention in CLAUDE.md:
  $title
Expected: type(scope): what it does
  Types: feat, fix, perf, refactor, docs, test, build, ci, chore, revert
  The scope is optional. No period at the end, 100 characters at most.
HELP
exit 1
