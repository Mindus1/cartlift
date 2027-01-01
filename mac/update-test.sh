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
# Up to 0.2.1 the app had another ID, so here the one that updates itself has that.
id=io.github.ferrichrome.cartlift
id_before=io.github.mindus1.cartlift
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
  set_value SUAllowsAutomaticUpdates bool true
  set_value SUAutomaticallyUpdate bool true
  set_value NSAppTransportSecurity dict ""
  /usr/libexec/PlistBuddy -c "Add :NSAppTransportSecurity:NSAllowsLocalNetworking bool true" "$plist"
  [ "$version" != 0.0.1 ] || set_value CFBundleIdentifier string "$id_before"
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
quit() {
  osascript -e 'tell application "Cartlift" to quit'
  for _ in $(seq 20); do pgrep -x Cartlift > /dev/null || break; sleep 1; done
}
run_and_quit() {
  # As if the last check was long ago.
  defaults delete "$id_before" SULastCheckTime 2> /dev/null || true
  local before
  before=$(grep -c "GET /Cartlift.dmg" "$work/server.log" || true)
  open "$app"
  for _ in $(seq 60); do [ "$(grep -c "GET /Cartlift.dmg" "$work/server.log" || true)" -gt "$before" ] && break; sleep 1; done
  # Without this, "nothing was installed" would prove nothing.
  [ "$(grep -c "GET /Cartlift.dmg" "$work/server.log" || true)" -gt "$before" ] || { echo "It didn't fetch the update." >&2; exit 1; }
  # Unpacking and checking the signature.
  sleep 10
  quit
  for _ in $(seq 25); do [ "$(installed 2> /dev/null)" = 0.0.2 ] && break; sleep 1; done
}

echo "A changed image has to be refused."
ditto "$work/0.0.1/Cartlift.app" "$app"
cp "$work/web/Cartlift.dmg" "$work/good.dmg"
printf 'x' | dd of="$work/web/Cartlift.dmg" bs=1 seek=100000 conv=notrunc 2> /dev/null
# Sparkle doesn't look for updates when an app is started for the first time.
defaults delete "$id_before" 2> /dev/null || true
open "$app"
sleep 5
quit
run_and_quit
[ "$(installed)" = 0.0.1 ] || { echo "It installed something that was changed." >&2; exit 1; }

echo "The right one has to be installed."
cp "$work/good.dmg" "$work/web/Cartlift.dmg"
run_and_quit
cat "$work/server.log"
[ "$(installed)" = 0.0.2 ] || { echo "It is still $(installed)." >&2; exit 1; }
codesign --verify --deep --strict "$app"
[ "$(defaults read "$app/Contents/Info" CFBundleIdentifier)" = "$id" ]
# Somebody who wants no updates gets none under the new ID either.
defaults delete "$id" 2> /dev/null || true
defaults write "$id_before" SUEnableAutomaticChecks -bool false
open "$app"
sleep 5
pgrep -x Cartlift > /dev/null || { echo "The new version doesn't start." >&2; exit 1; }
[ "$(defaults read "$id" SUEnableAutomaticChecks)" = 0 ] || { echo "It forgot what was set before." >&2; exit 1; }
echo "Updated from 0.0.1 to 0.0.2."
