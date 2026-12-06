#!/usr/bin/env bash
# Platform-only smoke; no player resources, screenshots or uploads.
set -euo pipefail
umask 077
test "$(uname -s)" = Darwin
test "$(uname -m)" = arm64
repo=$(cd "${1:?source checkout required}" && pwd -P)
app=$(cd "${2:?app bundle required}" && pwd -P)
test "$app" = "$repo/dist/clannad-remake-v2.1.1-darwin-arm64/CLANNAD.app"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
test "$(git -C "$repo" rev-parse HEAD)" = 83900fcce59354caba196428e84f5d0da5e99acc
test "$(git -C "$repo" rev-parse HEAD^{tree})" = 8210238e80b35471e0211fc1aa9729e63de063fa
test -d "$app/Contents/MacOS"
exe="$app/Contents/MacOS/clannad-remake"
test -x "$exe"
export HOME="$scratch/home" TMPDIR="$scratch/home/tmp" NATIVE_SMOKE_HOME="$scratch/home"
mkdir -p "$TMPDIR"
unset CLANNAD_RESOURCE_ROOT
codesign --verify --strict --deep --verbose=2 "$app"
mkdir "$scratch/empty-root"
# Source-defined early errors must return nonzero before opening dialogs.
python3 - "$exe" "$scratch/empty-root" <<'PY'
import subprocess, sys
exe, empty = sys.argv[1:]
cases = [
    ("INVALID_EXPLICIT_ROOT", ["--resource-root",empty], "资源目录不完整或无效"),
    ("SMOKE_REQUIRES_ROOT", ["--smoke-test"], "--smoke-test requires --resource-root"),
]
for name, args, marker in cases:
    result = subprocess.run([exe, *args], capture_output=True, timeout=20, text=True)
    if result.returncode <= 0 or marker not in result.stdout + result.stderr:
        print(f"{name}=FAIL returncode={result.returncode}", flush=True)
        raise SystemExit(1)
    print(f"{name}=PASS")
PY
# Build the probe only from the code-only workflow branch; no security settings
# modified. WindowServer observation does not need a screenshot or input access.
helper="${NATIVE_WINDOW_HELPER:?precompiled native window helper required}"
test -x "$helper"
# Use only the fixed fork checkout as the resource directory; no original audio.
# This observes two WindowServer metadata samples, not the rendered contents.
echo 'DIRECT_STARTUP_WITH_FIXED_ROOT'
NATIVE_DIRECT_CHILD=1 NATIVE_PROCESS_ONLY=0 "$helper" "$app" --resource-root "$repo" --setup-original-audio
echo 'STARTUP_WITH_FIXED_ROOT'
NATIVE_DIRECT_CHILD=0 NATIVE_PROCESS_ONLY=0 "$helper" "$app" --resource-root "$repo" --setup-original-audio
# Re-selection first shows a system-owned notification; PID window attribution
# is not reliable. Observe only process liveness, not the chooser or content.
echo 'STARTUP_WITHOUT_RESOURCE_ROOT'
if NATIVE_DIRECT_CHILD=0 NATIVE_PROCESS_ONLY=1 "$helper" "$app" --reselect-resource-root; then
    echo 'RESELECT_PROCESS_LIVENESS=PASS (dialog interaction not observed)'
else
    result=$?
    echo 'RESELECT_PROCESS_LIVENESS=UNCONFIRMED (dialog interaction not observed)'
    # Only observational failures with a confirmed owned process exit may be
    # diagnostic. Never swallow a launch-identity/timeout/cleanup failure.
    case "$result" in 5|6) ;; *) exit "$result";; esac
fi
codesign --verify --strict --deep --verbose=2 "$app"
echo 'POST_LAUNCH_APP_SIGNATURE=PASS'
echo 'NATIVE_WINDOW_SMOKE=PASS (no dialog selection, original audio or full gameplay asserted)'
