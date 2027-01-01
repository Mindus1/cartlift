#!/usr/bin/env bash
# Builds the Rust side for some processors and writes the Xcode project: mac/prepare.sh <version> <arm64|x86_64>...
set -euo pipefail
cd "$(dirname "$0")"
version=$1
shift
export MACOSX_DEPLOYMENT_TARGET=15.0
# "dev" takes what the tests of Rust have compiled already.
profile=${CARTLIFT_PROFILE:-release}

libraries=()
for processor in "$@"; do
  target=${processor/arm64/aarch64}-apple-darwin
  rustup target add "$target"
  cargo build --profile "$profile" --locked -p cartlift-bridge --target "$target"
  libraries+=("${CARGO_TARGET_DIR:-../target}/$target/${profile/dev/debug}/libcartlift_bridge.a")
done
rm -rf build/bridge
mkdir -p build/bridge
lipo -create "${libraries[@]}" -output build/libcartlift_bridge.a
cargo run --profile "$profile" --locked -p cartlift-bridge --features bindgen --bin uniffi-bindgen-swift -- \
  "${libraries[0]}" build/bridge --swift-sources --headers --modulemap --module-name cartlift_bridgeFFI --modulemap-filename module.modulemap

# Betas have a feed of their own. Apple wants "0.1.2b1" where we say "0.1.2-beta.1".
export CARTLIFT_VERSION=$version CARTLIFT_BUILD=${version/-beta./b}
if [[ $version == *-* ]]; then
  export CARTLIFT_FEED=${CARTLIFT_FEED:-https://raw.githubusercontent.com/ferrichrome/cartlift/updates/beta/appcast.xml}
else
  export CARTLIFT_FEED=${CARTLIFT_FEED:-https://github.com/ferrichrome/cartlift/releases/latest/download/appcast.xml}
fi
# Sparkle wants the same key in Base64.
key=$(tr -d '[:space:]' < "${CARTLIFT_KEY_FILE:-../assets/update-key.txt}")
if [[ $key =~ ^[0-9a-f]{64}$ ]]; then
  CARTLIFT_KEY=$(xxd -r -p <<< "$key" | base64)
else
  echo "No key for updates, so this build doesn't look for any." >&2
  CARTLIFT_KEY=none
fi
export CARTLIFT_KEY

if ! command -v xcodegen > /dev/null; then
  curl -sSfL --retry 3 -o build/xcodegen.zip https://github.com/yonaskolb/XcodeGen/releases/download/2.49.1/xcodegen.zip
  echo "85a9fc411a8d0c1679093b9cd56f6cc4d6b360758eb8a0819cc730e10730f63b  build/xcodegen.zip" | shasum -a 256 --check --quiet
  rm -rf build/xcodegen
  unzip -q build/xcodegen.zip -d build
  PATH=$PWD/build/xcodegen/bin:$PATH
fi
xcodegen generate --quiet
