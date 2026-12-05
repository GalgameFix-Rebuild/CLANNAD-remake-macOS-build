#!/usr/bin/env bash
# Run before Cargo. The TV ending importer needs the external libvorbis encoder.
set -euo pipefail
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

probe_vorbis() {
    ffmpeg -nostdin -hide_banner -loglevel error -y -f lavfi \
        -i anullsrc=r=48000:cl=stereo -t 0.25 -c:a libvorbis -q:a 6 \
        "$scratch/silence.ogg" || return 1
    local codec
    codec=$(ffprobe -v error -select_streams a:0 -show_entries stream=codec_name \
        -of default=nw=1:nk=1 "$scratch/silence.ogg") || return 1
    [[ "$codec" == vorbis ]] || return 1
    ffmpeg -nostdin -v error -xerror -i "$scratch/silence.ogg" -f null -
}

if ! probe_vorbis; then
    brew install ffmpeg-full
    bin="$(brew --prefix ffmpeg-full)/bin"
    export PATH="$bin:$PATH"
    probe_vorbis
    if [[ -n "${GITHUB_PATH:-}" ]]; then
        echo "$bin" >> "$GITHUB_PATH"
    else
        printf 'For subsequent build commands: export PATH=%q:$PATH\n' "$bin"
    fi
fi
command -v ffmpeg ffprobe
ffmpeg -version | sed -n '1p'
echo 'Verified libvorbis encode, Vorbis stream and decode'
