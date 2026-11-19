#!/usr/bin/env bash
set -euo pipefail
# Keep large embedded images, fonts and audio outside the small-data segment.
# Cargo applies this wrapper only to this workspace, preserving dependency caches.
exec "$@" -C code-model=medium
