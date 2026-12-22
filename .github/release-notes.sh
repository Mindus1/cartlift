#!/usr/bin/env bash
# Prints the section of a version from CHANGELOG.md, without its heading. Fails if there is none.
set -euo pipefail
notes=$(awk -v heading="## $1" '$0 == heading { found = 1; next } found && /^## / { exit } found' CHANGELOG.md)
[[ "$notes" =~ [^[:space:]] ]] || exit 1
printf '%s\n' "$notes" | sed '/./,$!d'
