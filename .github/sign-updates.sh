#!/usr/bin/env bash
# Prints update.txt for the packages in a folder: sign-updates.sh <version> <folder> <file with the secret key>
# src/update/list.rs reads it.
set -euo pipefail
version=$1 folder=$2 key=$3
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The entry of a system, and nothing if the release has no file for it.
entry() {
  local file="$folder/$2"
  [ -s "$file" ] || return 0
  jq -nc --arg system "$1" --arg name "$2" --argjson size "$(wc -c < "$file")" --arg sha256 "$(sha256sum < "$file" | cut -d ' ' -f 1)" \
    '{($system): {name: $name, size: $size, sha256: $sha256}}'
}

{
  entry windows-x64 "Cartlift-v$version-windows-x64.zip"
  entry linux-x64 "Cartlift-v$version-linux-x64.AppImage"
} | jq -sc --arg version "$version" '{version: $version, files: add}' > "$work/list"
openssl pkeyutl -sign -rawin -inkey "$key" -in "$work/list" -out "$work/signature"
od -An -vtx1 "$work/signature" | tr -d ' \n'
echo
cat "$work/list"
