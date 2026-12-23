#!/usr/bin/env bash
# Clicks through the app with invented games and leaves pictures of it: mac/test.sh <folder for the pictures>
set -euo pipefail
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")"

demo=$(mktemp -d)
CARTLIFT_DEMO=$demo cargo test --locked --manifest-path ../Cargo.toml --lib write_demo_files -- --ignored
export CARTLIFT_PROFILE=dev
./prepare.sh "$(../.github/version.sh)" "$(uname -m)"
rm -rf build/tests.xcresult
options=()
if [ "$(sw_vers -productVersion | cut -d . -f 1)" -lt 26 ]; then
  # The tool for icons in layers doesn't run here. The app that is given out is built on a newer system.
  options=(ASSETCATALOG_COMPILER_APPICON_NAME= "EXCLUDED_SOURCE_FILE_NAMES=*.icon")
fi
result=0
TEST_RUNNER_CARTLIFT_DEMO=$demo xcodebuild -quiet -project Cartlift.xcodeproj -scheme Cartlift -configuration Debug \
  -derivedDataPath build/xcode -destination "platform=macOS,arch=$(uname -m)" -resultBundlePath build/tests.xcresult \
  ${options[@]+"${options[@]}"} test || result=$?
if [ -e build/tests.xcresult ]; then
  xcrun xcresulttool export attachments --path build/tests.xcresult --output-path build/attachments > /dev/null
  xcrun xcresulttool get test-results summary --path build/tests.xcresult > build/summary.json
  # The files have names that say nothing. The list beside them knows the real ones.
  python3 - "$out" <<'PYTHON'
import json, pathlib, re, shutil, sys
source, target = pathlib.Path("build/attachments"), pathlib.Path(sys.argv[1])
for test in json.loads((source / "manifest.json").read_text()):
    for item in test["attachments"]:
        name = re.sub(r"_\d+_[0-9A-F-]{36}", "", item["suggestedHumanReadableName"])
        if name.endswith(".png"):
            shutil.copy(source / item["exportedFileName"], target / re.sub(r"[^\w .-]", "", name))
        elif name.startswith("App UI hierarchy"):
            shutil.copy(source / item["exportedFileName"], target / (re.sub(r"\W", "", test["testIdentifier"].split("/")[-1]) + ".txt"))
for failure in json.loads(pathlib.Path("build/summary.json").read_text()).get("testFailures", []):
    print("Failed:", failure.get("testName"), failure.get("failureText"))
PYTHON
fi
rm -rf "$demo"
exit "$result"
