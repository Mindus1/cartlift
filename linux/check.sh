#!/usr/bin/env bash
# Starts an AppImage or a package for Arch Linux in clean systems to find what is missing there: linux/check.sh <file>
set -euo pipefail
folder=$(cd "$(dirname "$1")" && pwd)
file=$(basename "$1")

# What any desktop has: a screen, a font, graphics.
ubuntu='apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq x11-utils xvfb xauth mesa-vulkan-drivers fontconfig fonts-dejavu-core'
fedora='dnf install -y -q xorg-x11-server-Xvfb xorg-x11-xauth xwininfo mesa-vulkan-drivers fontconfig dejavu-sans-fonts'
# shellcheck disable=SC2016 # The container expands it.
arch='pacman -Syu --noconfirm xorg-server-xvfb xorg-xauth xorg-xwininfo vulkan-swrast ttf-dejavu && pacman -U --noconfirm "/app/$FILE"'

# shellcheck disable=SC2016 # The container expands it.
unpack='
cd /tmp && cp "/app/$FILE" cartlift && chmod +x cartlift && ./cartlift --appimage-extract > /dev/null
missing=$(ldd squashfs-root/usr/bin/Cartlift | grep "not found" || true)
if [ -n "$missing" ]; then echo "Missing: $missing"; exit 1; fi
if ! ldd squashfs-root/usr/bin/Cartlift | grep -q "squashfs-root.*libxkbcommon-x11"; then echo "Its own libraries are not used"; exit 1; fi
program=./cartlift
'
# shellcheck disable=SC2016
installed='
missing=$(ldd /usr/bin/cartlift | grep "not found" || true)
if [ -n "$missing" ]; then echo "Missing: $missing"; exit 1; fi
program=cartlift
'
# shellcheck disable=SC2016
start='
export program
# Without graphics it goes on running, but there is no window.
cat > look <<"LOOK"
APPIMAGE_EXTRACT_AND_RUN=1 "$program" & running=$!
for _ in $(seq 40); do
  sleep 0.5
  kill -0 "$running" || { echo "Cartlift ended by itself"; exit 1; }
  if xwininfo -root -tree | grep -q "\"Cartlift\""; then sleep 2; kill "$running"; exit; fi
done
echo "There is no window"; exit 1
LOOK
timeout 60 xvfb-run -a bash look
'

check() {
  # xvfb-run waits forever if it is the first process, which --init prevents.
  if docker run --rm --init -e "FILE=$file" -v "$folder:/app:ro" "$1" bash -c "{ $2; } > /tmp/install.log 2>&1 || { tail /tmp/install.log; exit 1; }; $3 $start"; then
    echo "$1: runs"
  else
    echo "$1: does not run"
    return 1
  fi
}

case $file in
  *.pkg.tar.zst)
    check archlinux:latest "$arch" "$installed"
    exit
    ;;
esac
check ubuntu:22.04 "$ubuntu" "$unpack" & first=$!
check fedora:latest "$fedora" "$unpack" & second=$!
result=0
wait "$first" || result=1
wait "$second" || result=1
exit "$result"
