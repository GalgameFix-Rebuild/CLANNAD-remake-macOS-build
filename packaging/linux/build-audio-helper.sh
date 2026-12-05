#!/usr/bin/env bash
# Build the standalone OP00 reader and collect its matching redistribution files.
set -euo pipefail

out=$(mkdir -p "${1:?usage: build-audio-helper.sh OUTPUT_DIRECTORY}" && cd "$1" && pwd)
recipe_dir=$(cd "$(dirname "$0")" && pwd)
version=8.1.4
archive="ffmpeg-$version.tar.xz"
digest=8155bdaf6640bfcec206d543a152832d1737a225eb64edf7d9e4f912f0f04bac

cd "$out"
exec 9>.build.lock
flock 9
work=$(mktemp -d "$out/build.XXXXXX")
trap 'rm -r -- "$work"' EXIT
if [[ ! -f $archive ]]; then
    if [[ -f "$recipe_dir/$archive" ]]; then
        cp "$recipe_dir/$archive" "$work/$archive"
    else
        curl -fsSL --retry 3 "https://ffmpeg.org/releases/$archive" -o "$work/$archive"
    fi
    (cd "$work" && echo "$digest  $archive" | sha256sum --check --status)
    mv "$work/$archive" "$archive"
fi
echo "$digest  $archive" | sha256sum --check --status

tar -xJf "$archive" -C "$work"
cd "$work/ffmpeg-$version"
./configure --disable-autodetect --disable-everything --disable-network \
    --disable-doc --disable-debug --disable-x86asm --disable-shared --enable-static \
    --extra-ldflags=-static --disable-programs --enable-ffmpeg \
    --enable-protocol=file,pipe --enable-demuxer=asf --enable-muxer=wav,asf,null \
    --enable-decoder=wmav2,pcm_s16le --enable-encoder=pcm_s16le \
    --enable-filter=aresample,aformat,anull,atrim
make -j"${CLANNAD_BUILD_JOBS:-4}" ffmpeg
./ffmpeg -version >/dev/null
install -m 644 COPYING.LGPLv2.1 "$out/"
mv ffmpeg "$out/ffmpeg"
printf '%s\n' "$archive" > "$out/source.name"
