#!/usr/bin/env bash
# Makes the package for Arch Linux from the last commit: linux/arch/build.sh <version> <folder>
# It needs what is in makedepends and depends, and makepkg refuses to run as root.
set -euo pipefail
version=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# makepkg takes this instead of the source on GitHub, which isn't there before the release.
source=cartlift-$version.tar.gz
git archive --prefix "cartlift-$version/" -o "$work/$source" HEAD
sum=$(sha256sum < "$work/$source" | cut -d ' ' -f 1)
sed -e "s/@VERSION@/$version/" -e "s/@SHA256@/$sum/" linux/arch/PKGBUILD > "$work/PKGBUILD"
cd "$work"
PKGDEST=$out PKGEXT=.pkg.tar.zst makepkg
