#!/usr/bin/env bash
# Manual native CI for a fixed, already reviewed public-fork commit.
# No releases, signing secrets, player-provided resources or artifact uploads.
set -euo pipefail
umask 077
test "$(uname -s)" = Darwin
test "$(uname -m)" = arm64
source_sha=83900fcce59354caba196428e84f5d0da5e99acc
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export GIT_TERMINAL_PROMPT=0
printf 'Workflow revision: %s\nSource revision: %s\n' "$(git rev-parse HEAD)" "$source_sha"
sw_vers
xcrun clang --version
df -h .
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
python3 -B -m unittest discover -s tools -p test_macos_bundle.py -v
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
# Run the Darwin-specific resource publication regressions and persistence
# fixtures against the actual candidate, not just the standalone C probe.
cargo test --locked --lib persistence::atomic:: -- --test-threads=1
cargo test --locked --bin clannad-remake audio::setup -- --test-threads=1
cargo test --locked --bin clannad-remake ffmpeg_fallback_real_synthetic_audio -- --ignored --test-threads=1
echo 'NATIVE_REGRESSION=PASS'
