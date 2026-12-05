#!/usr/bin/env bash
# Verify the native executable on the ARM runner before any app packaging.
set -euo pipefail
binary="${1:?native executable path required}"
test "$(uname -m)" = arm64
file "$binary"
test "$(lipo -archs "$binary")" = arm64
ls -lh "$binary"
df -h "$(dirname "$binary")"
otool -L "$binary"
# Match the ad-hoc signing used by the existing macOS release coordinator.
# This does not use or claim a Developer ID or notarization.
if ! codesign --verify --strict --verbose=2 "$binary"; then
    echo 'Initial signature verification failed; refreshing local ad-hoc signature.'
fi
codesign --force --sign - "$binary"
codesign --verify --strict --verbose=2 "$binary"
# The policy verifier captures stderr, so print the initial launch separately
# to retain any dyld/kernel diagnostics if the process aborts before main().
"$binary" --audio-policy
python3 tools/verify_audio_policy.py --binary "$binary" --expect-missing-source
