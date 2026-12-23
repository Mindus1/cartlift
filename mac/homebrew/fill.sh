#!/usr/bin/env bash
# Prints the cask for a version: mac/homebrew/fill.sh <version> <SHA-256 of the disk image>
set -euo pipefail
version=$1 sha256=$2
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-beta\.[0-9]+)?$ && $sha256 =~ ^[0-9a-f]{64}$ ]] || { echo "This isn't a version with a checksum." >&2; exit 1; }
sed -e "s/@VERSION@/$version/" -e "s/@SHA256@/$sha256/" "$(dirname "$0")/cartlift.rb"
