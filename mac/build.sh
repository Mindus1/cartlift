#!/usr/bin/env bash
# Builds the app and its disk image: mac/build.sh <version> <folder>
set -euo pipefail
version=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")"

./prepare.sh "$version" arm64 x86_64
xcodebuild -quiet -project Cartlift.xcodeproj -scheme Cartlift -configuration Release -derivedDataPath build/xcode \
  -destination "generic/platform=macOS" ARCHS="arm64 x86_64" ONLY_ACTIVE_ARCH=NO build

rm -rf build/image
mkdir -p build/image
ditto build/xcode/Build/Products/Release/Cartlift.app build/image/Cartlift.app
codesign --verify --deep --strict build/image/Cartlift.app
ln -s /Applications build/image/Applications
hdiutil create -quiet -ov -volname Cartlift -srcfolder build/image -format ULFO "$out/Cartlift-v$version-macos-universal.dmg"
