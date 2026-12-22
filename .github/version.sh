#!/usr/bin/env bash
# Prints the version in Cargo.toml.
set -euo pipefail
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$(dirname "$0")/../Cargo.toml" | head -n 1)
[ -n "$version" ] || { echo "Cargo.toml has no version." >&2; exit 1; }
printf '%s\n' "$version"
