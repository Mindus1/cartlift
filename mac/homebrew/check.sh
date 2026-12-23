#!/usr/bin/env bash
# Installs the cask with a disk image that was just built, and removes it again: mac/homebrew/check.sh <disk image>
set -euo pipefail
[ ! -e /Applications/Cartlift.app ] || { echo "Cartlift is installed already, and this check would remove it with its settings." >&2; exit 1; }
image=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
version=$(basename "$image" | sed -E 's/^Cartlift-v(.*)-macos-universal\.dmg$/\1/')
here=$(cd "$(dirname "$0")" && pwd)
export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_CLEANUP=1

brew tap-new --no-git cartlift/check > /dev/null
trap 'brew uninstall --cask --force --zap cartlift/check/cartlift > /dev/null 2>&1 || true; brew untap --force cartlift/check' EXIT
tap=$(brew --repository cartlift/check)
mkdir -p "$tap/Casks"
cask=$tap/Casks/cartlift.rb
"$here/fill.sh" "$version" "$(shasum -a 256 "$image" | cut -d ' ' -f 1)" > "$cask"
brew style "$cask"
# Homebrew only looks into sources that somebody trusts.
brew trust cartlift/check
brew audit --cask cartlift/check/cartlift

# The release isn't there yet, so the image comes from here.
sed -i '' "s|^  url .*|  url \"file://$image\"|" "$cask"
brew install --cask cartlift/check/cartlift
app=/Applications/Cartlift.app
[ "$(defaults read "$app/Contents/Info" CFBundleShortVersionString)" = "$version" ]
codesign --verify --deep --strict "$app"
brew uninstall --cask --zap cartlift/check/cartlift
[ ! -e "$app" ] || { echo "The app is still there." >&2; exit 1; }
