#!/usr/bin/env bash
# Manual native CI for a fixed, already reviewed public-fork commit.
# No releases, signing secrets, player-provided resources or artifact uploads.
set -euo pipefail
umask 077
test "$(uname -s)" = Darwin
test "$(uname -m)" = arm64
# A manual session and unattended window probe have different lifecycles.
if [[ "${NATIVE_RUNTIME_SMOKE:-0}" == 1 && "${NATIVE_MANUAL_SESSION:-0}" == 1 ]]; then
    echo 'Choose exactly one native workflow mode' >&2
    exit 2
fi
source_sha=41203fb1f52b17603adc4c4da0c78ae84014b34e
workflow_root="$(cd "$(dirname "$0")/.." && pwd -P)"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export GIT_TERMINAL_PROMPT=0
printf 'Workflow revision: %s\nSource revision: %s\n' "$(git rev-parse HEAD)" "$source_sha"
sw_vers
xcrun clang --version
df -h .
if [[ "${NATIVE_RUNTIME_SMOKE:-0}" == 1 ]]; then
    # Validate native test helper before the costly source checkout/build.
    xcrun clang -arch arm64 -fobjc-arc -Wall -Wextra -framework Cocoa -framework CoreGraphics \
        "$workflow_root/ci/launch-window.m" -o "$scratch/launch-window"
    export NATIVE_WINDOW_HELPER="$scratch/launch-window"
    export NATIVE_SMOKE_HOME="$scratch/window-home"
    mkdir -p "$NATIVE_SMOKE_HOME/tmp"
    # Fail cheaply if this VM has no usable LaunchServices/WindowServer
    # session. Never modify accessibility, recording or security settings.
    fixture="$scratch/WindowFixture.app"
    mkdir -p "$fixture/Contents/MacOS"
    cat > "$fixture/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>window-fixture</string>
<key>CFBundleIdentifier</key><string>org.example.native-window-probe</string>
<key>CFBundleName</key><string>WindowFixture</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
</dict></plist>
PLIST
    xcrun clang -arch arm64 -fobjc-arc -Wall -Wextra -framework Cocoa \
        "$workflow_root/ci/window-fixture.m" -o "$fixture/Contents/MacOS/window-fixture"
    codesign --force --sign - "$fixture"
    NATIVE_DIRECT_CHILD=0 NATIVE_PROCESS_ONLY=0 "$NATIVE_WINDOW_HELPER" "$fixture" "$NATIVE_SMOKE_HOME"
    # Simulate staging-to-final move on a signed synthetic bundle; test
    # exact-child diagnostics and LaunchServices before expensive build.
    mkdir -p "$scratch/final with spaces"
    moved="$scratch/final with spaces/WindowFixture.app"
    mv "$fixture" "$moved"
    codesign --verify --strict --deep --verbose=2 "$moved"
    NATIVE_DIRECT_CHILD=1 NATIVE_PROCESS_ONLY=0 "$NATIVE_WINDOW_HELPER" "$moved" "$NATIVE_SMOKE_HOME"
    NATIVE_DIRECT_CHILD=0 NATIVE_PROCESS_ONLY=0 "$NATIVE_WINDOW_HELPER" "$moved" "$NATIVE_SMOKE_HOME"
    echo 'SYNTHETIC_MOVED_BUNDLE=PASS'
    echo 'SYNTHETIC_WINDOW_PREFLIGHT=PASS'
fi
# Fetch exactly the reviewed source from this same public fork; materialize
# only the paths approved in its desktop.yml sparse checkout.
git init -q "$scratch/source"
cd "$scratch/source"
git remote add origin https://github.com/GalgameFix-Rebuild/CLANNAD-remake-macOS-build.git
git config remote.origin.promisor true
git config remote.origin.partialclonefilter blob:none
git sparse-checkout set --no-cone --stdin <<'PATTERNS'
/*
!/assets/direction/opening-*-v5.json
!/assets/story/opening-*-v5.json
/assets/direction/opening-school-ending-complete-v5.json
/assets/direction/opening-after90-complete-v5.json
/assets/direction/opening-after89-complete-v5.json
/assets/story/opening-school-ending-complete-v5.json
PATTERNS
git fetch --no-tags --depth=1 --filter=blob:none origin "$source_sha"
git -c advice.detachedHead=false checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "$source_sha"
test -z "$(git status --porcelain)"
printf 'Verified checkout: %s\n' "$(git rev-parse HEAD)"
python3 --version
node --version
python3 tools/verify_audio_policy.py --source .
python3 tools/export_timeline.py --check
# The probe established that the runner has no Rust or FFmpeg preinstalled.
# Pin the minimum supported compiler explicitly rather than floating stable.
export RUSTUP_HOME="$scratch/rustup" CARGO_HOME="$scratch/cargo"
curl --proto '=https' --tlsv1.2 -fsS https://sh.rustup.rs -o "$scratch/rustup-init.sh"
bash "$scratch/rustup-init.sh" -y --profile minimal --default-toolchain 1.94.0 --no-modify-path
export PATH="$CARGO_HOME/bin:$PATH"
rustc -Vv
cargo -V
rustup show active-toolchain
test "$(rustc -Vv | sed -n 's/^host: //p')" = aarch64-apple-darwin
# The previous native launch caught a source-alias/runtime-store mismatch.
# Reproduce the exact metadata-only check cheaply on the native filesystem,
# before installing FFmpeg and performing any substantial compile.
rustc --edition 2024 --test build_support/resource_descriptor.rs -o "$scratch/resource-descriptor-tests"
"$scratch/resource-descriptor-tests"
python3 "$workflow_root/ci/descriptor-metadata.py" "$scratch/source" "$scratch"

# Reuse the exact fork's real libvorbis encode/decode check. It writes the
# fallback ffmpeg-full path to a private file; apply that to this same shell.
export GITHUB_PATH="$scratch/helper-path"
touch "$GITHUB_PATH"
bash .github/ci/macos-ffmpeg.sh
while IFS= read -r helper_path; do
    test -d "$helper_path"
    export PATH="$helper_path:$PATH"
done < "$GITHUB_PATH"
unset GITHUB_PATH
command -v ffmpeg ffprobe
ffmpeg -version | sed -n '1p'
ffprobe -version | sed -n '1p'
if [[ "${NATIVE_RUNTIME_SMOKE:-0}" != 1 && "${NATIVE_MANUAL_SESSION:-0}" != 1 ]]; then
    python3 -B -m unittest discover -s tools -p test_macos_bundle.py -v
fi
export CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_INCREMENTAL=0
cargo build --locked --bin clannad-remake
python3 .github/ci/check-macos-layout.py target/debug/clannad-remake
bash .github/ci/macos-executable.sh target/debug/clannad-remake
# Verify a real local .app archive with the existing packager, but do not
# upload or publish any executable or archive. Debug profile needs no key.
python3 tools/package.py --profile debug
find dist -type f -name '*.zip' -print -exec ls -lh {} \; -exec shasum -a 256 {} \;
echo 'NATIVE_DEBUG_PACKAGE=PASS (private ephemeral ZIP, no upload or release)'
df -h .
echo 'NATIVE_BUILD_CHECK=PASS (Darwin primitives passed separately; full interactive tests pending)'

if [[ "${NATIVE_RUNTIME_SMOKE:-0}" == 1 ]]; then
    app="$scratch/source/dist/clannad-remake-v2.1.1-darwin-arm64/CLANNAD.app"
    bash "$workflow_root/ci/native-launch-smoke.sh" "$scratch/source" "$app"
fi

if [[ "${NATIVE_MANUAL_SESSION:-0}" == 1 ]]; then
    # Keep verified outputs ONLY in this disposable private VM for a human
    # tester using Codemagic's official temporary remote session. No artifact
    # configuration or sleeping loop. Automatic VM teardown removes files.
    app="$scratch/source/dist/clannad-remake-v2.1.1-darwin-arm64/CLANNAD.app"
    test -d "$app"
    codesign --verify --strict --deep --verbose=2 "$app"
    printf 'MANUAL_SESSION_SOURCE_ROOT=%s\n' "$scratch/source"
    printf 'MANUAL_SESSION_APP=%s\n' "$app"
    echo 'MANUAL_SESSION_READY: connect via official temporary access only; no player assets or package uploads; stop after tests.'
    # Only a successful manual-session workflow retains the private scratch.
    trap - EXIT
fi
