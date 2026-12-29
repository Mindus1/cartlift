#!/usr/bin/env python3
"""Checks that THIRD-PARTY.md names every library whose code is in the programs: .github/third-party.py

A new one also needs its copyright notice there, and its license text if that is a new one. Libraries that only run while
building aren't in the programs.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BUILDS = [
    ("x86_64-pc-windows-msvc", "cartlift"),
    ("x86_64-unknown-linux-gnu", "cartlift"),
    ("aarch64-apple-darwin", "cartlift-bridge"),
    ("x86_64-apple-darwin", "cartlift-bridge"),
]


def used(target, package):
    tree = ["cargo", "tree", "--locked", "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}"]
    lines = subprocess.run([*tree, "--target", target, "--package", package], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    return {line.split()[0] for line in lines.splitlines() if line}


def main():
    named = set(re.findall(r"^\| \[?([\w-]+)", (ROOT / "THIRD-PARTY.md").read_text("utf-8"), re.M))
    needed = set().union(*(used(*build) for build in BUILDS)) - {"cartlift", "cartlift-bridge"}
    missing = sorted(needed - named)
    print("\n".join(f"THIRD-PARTY.md doesn't name {name}." for name in missing) or f"THIRD-PARTY.md names all {len(needed)} libraries.")
    sys.exit(bool(missing))


if __name__ == "__main__":
    main()
