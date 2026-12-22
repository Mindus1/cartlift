#!/usr/bin/env bash
# Fails unless update.txt is signed with the key whose public half is in assets/update-key.txt.
set -euo pipefail
list=$1
key=$(tr -d '[:space:]' < "$(dirname "$0")/../assets/update-key.txt")
[[ $key =~ ^[0-9a-f]{64}$ ]] || { echo "assets/update-key.txt has no key. .github/new-update-key.sh makes one." >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bytes() { sed 's/../\\x&/g' | { read -r text; printf '%b' "$text"; }; }
# What comes before the key says that it is one for Ed25519.
echo "302a300506032b6570032100$key" | bytes > "$work/key"
head -n 1 "$list" | bytes > "$work/signature"
tail -n +2 "$list" > "$work/signed"
openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey "$work/key" -in "$work/signed" -sigfile "$work/signature"
