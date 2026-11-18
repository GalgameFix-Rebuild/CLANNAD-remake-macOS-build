#!/usr/bin/env bash
set -euo pipefail
project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$project_root"
if [[ ${1-} == --release ]]; then
    shift
    if [[ ! -x target/release/clannad-remake ]]; then
        printf 'Release executable not found. Build it with: bash tools/build.sh build --release --locked\n' >&2
        exit 1
    fi
    exec target/release/clannad-remake "$@"
fi
if [[ -x target/debug/clannad-remake ]]; then
    exec target/debug/clannad-remake "$@"
elif [[ -x target/release/clannad-remake ]]; then
    exec target/release/clannad-remake "$@"
else
    bash tools/build.sh build --locked
    exec target/debug/clannad-remake "$@"
fi
