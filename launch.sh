#!/usr/bin/env bash
set -euo pipefail
project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$project_root"
if [[ -x target/release/clannad-remake ]]; then
    exec target/release/clannad-remake "$@"
elif [[ -x target/debug/clannad-remake ]]; then
    exec target/debug/clannad-remake "$@"
else
    bash tools/build.sh build --locked
    exec target/debug/clannad-remake "$@"
fi
