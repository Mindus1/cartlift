#!/usr/bin/env bash
# Lets an installed Cartlift update itself for real: mac/update-test.sh <disk image>
# It makes two versions of the app in the image, with a key and a feed that only exist here.
set -euo pipefail
image=$1
here=$(cd "$(dirname "$0")" && pwd)
OPENSSL=${OPENSSL:-$(brew --prefix openssl@3)/bin/openssl}
export OPENSSL
work=$(mktemp -d)
app=/Applications/Cartlift.app
[ ! -e "$app" ] || { echo "$app is there already, and this test would replace it." >&2; exit 1; }
server=
cleanup() {
  [ -z "$server" ] || kill "$server" 2> /dev/null || true
  pkill -x Cartlift || true
  rm -rf "$app" "$work"
}
trap cleanup EXIT

"$OPENSSL" genpkey -algorithm ed25519 -out "$work/key.pem"
public=$("$OPENSSL" pkey -in "$work/key.pem" -pubout -outform DER | tail -c 32 | base64)
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/mounted" "$image"
for version in 0.0.1 0.0.2; do
  mkdir -p "$work/$version"
  ditto "$work/mounted/Cartlift.app" "$work/$version/Cartlift.app"
  plist=$work/$version/Cartlift.app/Contents/Info.plist
  set_value() { /usr/libexec/PlistBuddy -c "Delete :$1" "$plist" 2> /dev/null || true; /usr/libexec/PlistBuddy -c "Add :$1 $2 $3" "$plist"; }
  set_value CFBundleVersion string "$version"
  set_value CFBundleShortVersionString string "$version"
  set_value SUFeedURL string http://localhost:8765/appcast.xml
  set_value SUPublicEDKey string "$public"
  # Without questions: it fetches the update by itself and installs it when it is quit.
  set_value SUAutomaticallyUpdate bool true
  set_value NSAppTransportSecurity dict ""
  /usr/libexec/PlistBuddy -c "Add :NSAppTransportSecurity:NSAllowsLocalNetworking bool true" "$plist"
  codesign --force --sign - "$work/$version/Cartlift.app"
done
hdiutil detach -quiet "$work/mounted"

mkdir "$work/web"
hdiutil create -quiet -volname Cartlift -srcfolder "$work/0.0.2" -format ULFO "$work/web/Cartlift.dmg"
echo "Notes" > "$work/notes.md"
"$here/appcast.sh" 0.0.2 "$work/web/Cartlift.dmg" "$work/key.pem" "$work/notes.md" http://localhost:8765/Cartlift.dmg > "$work/web/appcast.xml"
python3 -m http.server 8765 --bind localhost --directory "$work/web" > "$work/server.log" 2>&1 &
server=$!

installed() { defaults read "$app/Contents/Info" CFBundleShortVersionString; }
run_and_quit() {
  defaults delete io.github.mindus1.cartlift 2> /dev/null || true
  : > "$work/server.log"
  open "$app"
  for _ in $(seq 60); do grep -q "GET /Cartlift.dmg" "$work/server.log" && break; sleep 1; done
  # Unpacking and checking the signature.
  sleep 10
  osascript -e 'tell application "Cartlift" to quit'
  for _ in $(seq 40); do [ "$(installed 2> /dev/null)" = 0.0.2 ] && break; sleep 1; done
}

echo "A changed image has to be refused."
ditto "$work/0.0.1/Cartlift.app" "$app"
cp "$work/web/Cartlift.dmg" "$work/good.dmg"
printf 'x' | dd of="$work/web/Cartlift.dmg" bs=1 seek=100000 conv=notrunc 2> /dev/null
run_and_quit
cat "$work/server.log"
[ "$(installed)" = 0.0.1 ] || { echo "It installed something that was changed." >&2; exit 1; }

echo "The right one has to be installed."
cp "$work/good.dmg" "$work/web/Cartlift.dmg"
run_and_quit
cat "$work/server.log"
[ "$(installed)" = 0.0.2 ] || { echo "It is still $(installed)." >&2; exit 1; }
codesign --verify --deep --strict "$app"
open "$app"
sleep 5
pgrep -x Cartlift > /dev/null || { echo "The new version doesn't start." >&2; exit 1; }
echo "Updated from 0.0.1 to 0.0.2."
