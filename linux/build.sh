#!/usr/bin/env bash
# Builds Cartlift and packs it as an AppImage: linux/build.sh <version> <folder>
# The oldest glibc it runs with is the one of the system that builds it.
set -euo pipefail
version=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")/.."
id=io.github.ferrichrome.cartlift
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fetch() {
  curl -sSfL --retry 3 -o "$work/$1" "$2"
  echo "$3  $work/$1" | sha256sum --check --quiet
}

# The program looks for the libraries beside it, and so do these for each other. LD_LIBRARY_PATH would
# also reach the programs that Cartlift starts.
# shellcheck disable=SC2016 # The loader expands $ORIGIN.
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C link-arg=-Wl,--disable-new-dtags,-rpath,$ORIGIN/../lib'
cargo build --release --locked

app=$work/app
mkdir -p "$app/usr/bin" "$app/usr/lib" "$app/usr/share/doc/cartlift"
cp "${CARGO_TARGET_DIR:-target}/release/Cartlift" "$app/usr/bin/"
strip "$app/usr/bin/Cartlift"
# Not every system has these.
for library in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do
  cp -L "/usr/lib/x86_64-linux-gnu/$library" "$app/usr/lib/"
done
for package in libxkbcommon0 libxkbcommon-x11-0 libxcb-xkb1; do
  cp -L "/usr/share/doc/$package/copyright" "$app/usr/share/doc/cartlift/$package.txt"
done
cp LICENSE THIRD-PARTY.md "$app/usr/share/doc/cartlift/"
cp "linux/$id.desktop" "$app/"
cp assets/icon.png "$app/$id.png"
ln -s usr/bin/Cartlift "$app/AppRun"

fetch appimagetool https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
  ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
fetch runtime https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
  2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
chmod +x "$work/appimagetool"
fetch runtime.txt https://raw.githubusercontent.com/AppImage/type2-runtime/20251108/LICENSE \
  aa154fc9070614bbe7921f89db11efd1dba7a1f3a41685958110e2230f9c0ca1
cp "$work/runtime.txt" "$app/usr/share/doc/cartlift/appimage-runtime.txt"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$work/appimagetool" --no-appstream --runtime-file "$work/runtime" \
  "$app" "$out/Cartlift-v$version-linux-x64.AppImage"
