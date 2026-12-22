#!/usr/bin/env bash
# Starts an AppImage in clean systems to find what is missing there: linux/check.sh <AppImage>
set -euo pipefail
folder=$(cd "$(dirname "$1")" && pwd)
file=$(basename "$1")

# What any desktop has: a screen, a font, graphics.
ubuntu='apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq xvfb xauth mesa-vulkan-drivers fontconfig fonts-dejavu-core'
fedora='dnf install -y -q xorg-x11-server-Xvfb xorg-x11-xauth mesa-vulkan-drivers fontconfig dejavu-sans-fonts'

start='
cd /tmp && cp "/app/$FILE" cartlift && chmod +x cartlift && ./cartlift --appimage-extract > /dev/null
missing=$(ldd squashfs-root/usr/bin/Cartlift | grep "not found" || true)
if [ -n "$missing" ]; then echo "Missing: $missing"; exit 1; fi
if ! ldd squashfs-root/usr/bin/Cartlift | grep -q "squashfs-root.*libxkbcommon-x11"; then echo "Its own libraries are not used"; exit 1; fi
# 124 says that it was still running when the time was over.
code=0; APPIMAGE_EXTRACT_AND_RUN=1 timeout 10 xvfb-run -a ./cartlift || code=$?
if [ "$code" != 124 ]; then echo "Cartlift ended with $code"; exit 1; fi
'

check() {
  if docker run --rm -e "FILE=$file" -v "$folder:/app:ro" "$1" bash -c "{ $2; } > /tmp/install.log 2>&1 || { tail /tmp/install.log; exit 1; }; $start"; then
    echo "$1: runs"
  else
    echo "$1: does not run"
    return 1
  fi
}

check ubuntu:22.04 "$ubuntu" & first=$!
check fedora:latest "$fedora" & second=$!
result=0
wait "$first" || result=1
wait "$second" || result=1
exit "$result"
