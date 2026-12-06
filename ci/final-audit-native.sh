#!/usr/bin/env bash
# Manual, private personal-test app build. No formal release, signing secrets,
# public posting or external publishing. Player-owned data is a temporary
# input only, outside the app and artifact directories.
# Export only the exact verified test archive after every native check passes.
set -euo pipefail
umask 077
test "$(uname -s)" = Darwin
test "$(uname -m)" = arm64
source_sha=767009cbfae3e958baeb01edaf7c47b33efe7472
source_tree=68f41b9f4305bfc9a3f62aa7cfad1bcf34969d82
workflow_root="$(cd "$(dirname "$0")/.." && pwd -P)"
scratch=$(mktemp -d)
delivery_stage=""
cleanup() {
    rm -rf -- "$scratch"
    if [[ -n "$delivery_stage" ]]; then rm -rf -- "$delivery_stage"; fi
}
trap cleanup EXIT
export GIT_TERMINAL_PROMPT=0
printf 'Workflow revision: %s\nSource revision: %s\n' "$(git -C "$workflow_root" rev-parse HEAD)" "$source_sha"
sw_vers
xcrun clang --version
df -h .
# Acquire the actual explicitly authorized private input before expensive work.
python3 "$workflow_root/ci/private-qa-input.py" "$scratch" | tee "$scratch/private-input-summary.txt"
unset CLANNAD_PRIVATE_QA_INPUT
# Compile the already-reviewed WindowServer observation probe without privileged
# or synthetic input events. The real app must pass the observed native window.
xcrun clang -arch arm64 -fobjc-arc -Wall -Wextra -framework Cocoa -framework CoreGraphics \
    "$workflow_root/ci/launch-window.m" -o "$scratch/launch-window"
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
test "$(git rev-parse HEAD^{tree})" = "$source_tree"
test -z "$(git status --porcelain)"
printf 'Verified checkout/tree: %s %s\n' "$source_sha" "$source_tree"

python3 --version
node --version
python3 tools/verify_audio_policy.py --source .
python3 tools/export_timeline.py --check
# Native synthetic app+resource+helper fixtures, early before expensive build.
python3 -B -m unittest discover -s tools -p test_macos_bundle.py -v
export RUSTUP_HOME="$scratch/rustup" CARGO_HOME="$scratch/cargo"
curl --proto '=https' --tlsv1.2 -fsS https://sh.rustup.rs -o "$scratch/rustup-init.sh"
bash "$scratch/rustup-init.sh" -y --profile minimal --default-toolchain 1.94.0 --no-modify-path
export PATH="$CARGO_HOME/bin:$PATH"
rustc -Vv
cargo -V
test "$(rustc -Vv | sed -n 's/^host: //p')" = aarch64-apple-darwin
rustc --edition 2024 --test build_support/resource_descriptor.rs -o "$scratch/resource-descriptor-tests"
"$scratch/resource-descriptor-tests"
python3 "$workflow_root/ci/descriptor-metadata.py" "$scratch/source" "$scratch"

# Native runtime helper: verified official LGPL source + tiny synthetic audio,
# distinct from the build-time FFmpeg/libvorbis encoder.
bash packaging/macos/build-audio-helper.sh "$scratch/audio-helper"
export GITHUB_PATH="$scratch/helper-path"
touch "$GITHUB_PATH"
bash .github/ci/macos-ffmpeg.sh
while IFS= read -r helper_path; do
    test -d "$helper_path"
    export PATH="$helper_path:$PATH"
done < "$GITHUB_PATH"
unset GITHUB_PATH

export CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --locked --bin clannad-remake
python3 .github/ci/check-macos-layout.py target/debug/clannad-remake
bash .github/ci/macos-executable.sh target/debug/clannad-remake
# Explicit controlled test package sourcing only resources already in this fixed
# authorized fork checkout. Packager selects exact external descriptors; no
# original-game directory is present. Source/license files accompany the helper.
python3 tools/package.py --profile debug --bundle-resource-root "$PWD" --bundle-audio-helper "$scratch/audio-helper"
name=clannad-remake-v2.1.1-darwin-arm64-local-resources-helper
archive="$scratch/source/dist/$name.zip"
test -f "$archive"
mkdir "$scratch/unpacked"
/usr/bin/ditto -x -k "$archive" "$scratch/unpacked"
app="$scratch/unpacked/$name/CLANNAD.app"
test -d "$app/Contents/Resources"
test -x "$app/Contents/Helpers/ffmpeg"
codesign --verify --strict --deep --verbose=2 "$app"
codesign --verify --strict --verbose=2 "$app/Contents/Helpers/ffmpeg"
# Recheck helper from the actual archive without invoking Homebrew or player data.
(
    source "$scratch/source/packaging/macos/build-audio-helper.sh"
    probe_runtime "$app/Contents/Helpers/ffmpeg" "$scratch/extracted-helper-probe"
)
echo 'EXTRACTED_AUDIO_HELPER=PASS'
exe="$app/Contents/MacOS/clannad-remake"
"$exe" --resource-descriptors > "$scratch/extracted-inventory.json"
python3 - "$app/Contents/Resources" "$scratch/extracted-inventory.json" <<'PY'
import json, pathlib, sys
root=pathlib.Path(sys.argv[1])
d=json.loads(pathlib.Path(sys.argv[2]).read_text())
assert d["schema"]==1
entries=d["resources"]
assert len(entries)==1685
assert all((root/e["relative"]).is_file() and not (root/e["relative"]).is_symlink() and (root/e["relative"]).stat().st_size==e["length"] for e in entries)
size=sum(e["length"] for e in entries)
print(f"EXTRACTED_BUNDLE_RESOURCE_INVENTORY=PASS entries={len(entries)} bytes={size}")
PY
# Observe launch of the extracted app with no explicit source/directory path.
# No original audio is available; the native audio setup window is expected.
# Check code's technical marker and renderer, not screenshots or player content.
export NATIVE_SMOKE_HOME="$scratch/window-home"
mkdir -p "$NATIVE_SMOKE_HOME/tmp"
unset CLANNAD_RESOURCE_ROOT
NATIVE_DIRECT_CHILD=1 NATIVE_PROCESS_ONLY=0 "$scratch/launch-window" "$app" --setup-original-audio | tee "$scratch/direct-evidence.log"
grep -F 'MACOS_RESOURCE_ROOT_SOURCE=bundle' "$scratch/direct-evidence.log"
grep -F 'DIRECT_TECHNICAL_LOG: Renderer:' "$scratch/direct-evidence.log"
NATIVE_DIRECT_CHILD=0 NATIVE_PROCESS_ONLY=0 "$scratch/launch-window" "$app" --setup-original-audio
codesign --verify --strict --deep --verbose=2 "$app"
echo 'BUNDLE_AUTOMATIC_ROOT_WINDOW_SIGNATURE=PASS'
# Test the real extracted signed app against the player's own media, not a bundled copy.
python3 "$workflow_root/ci/private-qa-native.py" "$exe" "$scratch" | tee "$scratch/private-native-summary.txt"
codesign --verify --strict --deep --verbose=2 "$app"

# No exported files exist before all checks above. No publish configuration.
# The user can download the authenticated Codemagic build artifact and arrange
# controlled volunteer testing; do not generate/share public download URLs.
export_dir="$workflow_root/volunteer-delivery"
test ! -e "$export_dir"
delivery_stage=$(mktemp -d "$workflow_root/.volunteer-delivery.XXXXXX")
test_archive="CLANNAD-macOS-ARM64-test-${source_sha:0:8}.zip"
mv "$archive" "$delivery_stage/$test_archive"
(
    cd "$delivery_stage"
    shasum -a 256 "$test_archive" > SHA256SUMS.txt
    ls -lh "$test_archive"
    cat SHA256SUMS.txt
    printf 'source_sha=%s\nsource_tree=%s\nmode=private-app-only-test\nprivate_native_qa=passed\nphysical_mac_acceptance=pending\n' "$source_sha" "$source_tree" > BUILD-SHA.txt
)
cp "$workflow_root/ci/volunteer-test-readme.txt" "$delivery_stage/TEST-README.txt"
cat "$scratch/private-input-summary.txt" "$scratch/private-native-summary.txt" > "$delivery_stage/QA-RESULT.txt"
mv "$delivery_stage" "$export_dir"
delivery_stage=""
echo 'PERSONAL_TEST_APP_ARTIFACT_READY (original data absent; physical interaction pending)'
df -h .
