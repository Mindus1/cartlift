#!/usr/bin/env bash
# Packs target/release/Cartlift.exe as an installer: windows/build.sh <version> <folder>
set -euo pipefail
version=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl -sSfL --retry 3 -o "$work/setup.exe" https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe
echo "a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c  $work/setup.exe" | sha256sum --check --quiet
# Git Bash would take the options for paths.
export MSYS_NO_PATHCONV=1
# Portable, so that nothing stays on this computer.
"$work/setup.exe" /VERYSILENT /SUPPRESSMSGBOXES /PORTABLE=1 "/DIR=$(cygpath -w "$work/inno")"
"$work/inno/ISCC.exe" /Q "/DVersion=$version" "/O$(cygpath -w "$out")" cartlift.iss
