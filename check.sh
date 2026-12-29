#!/usr/bin/env bash
# Everything CI checks, on this computer.
#   ./check.sh            all of it, before a pull request
#   ./check.sh lint       only clippy
#   ./check.sh code       clippy and the tests
#   ./check.sh coverage   counts how many lines the tests reach
set -euo pipefail
cd "$(dirname "$0")"

lint() { cargo clippy --locked --all-targets -- -D warnings; }
code() {
  lint
  cargo nextest run --locked
}

case ${1:-all} in
  lint) lint ;;
  code) code ;;
  coverage)
    rustup component add llvm-tools
    # main.rs only opens the window of the program itself. No test can do that.
    # Without --no-rustc-wrapper the report finds no data on Windows.
    cargo llvm-cov nextest --locked --no-rustc-wrapper --ignore-filename-regex 'src[/\\]main\.rs$' --fail-under-lines 85
    ;;
  all)
    cargo fmt --check
    code
    if command -v shellcheck > /dev/null; then
      git ls-files -z '*.sh' '.githooks/*' | xargs -0 shellcheck
    else
      echo "shellcheck isn't here, so nobody looked at the scripts."
    fi
    if command -v actionlint > /dev/null; then
      actionlint
    else
      echo "actionlint isn't here, so nobody looked at the workflows."
    fi
    ;;
  *) echo "Usage: ./check.sh [lint|code|coverage]" >&2 && exit 2 ;;
esac
