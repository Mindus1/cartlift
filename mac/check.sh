#!/usr/bin/env bash
# Opens the app in a disk image and looks for its window: mac/check.sh <disk image>
set -euo pipefail
if pgrep -x Cartlift > /dev/null; then echo "Cartlift is running, and this check would end it." >&2; exit 1; fi
work=$(mktemp -d)
trap 'pkill -x Cartlift || true; rm -rf "$work"' EXIT
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/mounted" "$1"
ditto "$work/mounted/Cartlift.app" "$work/Cartlift.app"
[ "$(readlink "$work/mounted/Applications")" = /Applications ]
hdiutil detach -quiet "$work/mounted"
codesign --verify --deep --strict "$work/Cartlift.app"
[ "$(lipo -archs "$work/Cartlift.app/Contents/MacOS/Cartlift" | tr ' ' '\n' | sort | xargs)" = "arm64 x86_64" ]
open "$work/Cartlift.app"
for _ in $(seq 40); do
  sleep 0.5
  if swift - <<'SWIFT'
import CoreGraphics
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
let isThere = windows.contains { $0["kCGWindowOwnerName"] as? String == "Cartlift" && $0["kCGWindowLayer"] as? Int == 0 }
if !isThere { fatalError() }
SWIFT
  then echo "It has a window."; exit; fi
done 2> /dev/null
echo "There is no window." >&2
exit 1
