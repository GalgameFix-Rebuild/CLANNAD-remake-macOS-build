#!/usr/bin/env bash
# Exercise the native linker before building the large application.
set -euo pipefail
test "$(uname -m)" = arm64
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/probe.c" <<'C'
#include <CoreFoundation/CoreFoundation.h>
int main(void) {
    return CFStringGetLength(CFSTR("native link layout probe")) == 24 ? 0 : 1;
}
C
clang -arch arm64 -framework CoreFoundation "$tmp/probe.c" -o "$tmp/default"
python3 .github/ci/check-macos-layout.py "$tmp/default"
"$tmp/default"
clang -arch arm64 -framework CoreFoundation "$tmp/probe.c" \
    -Wl,-segaddr,__TEXT,0x400000000 -o "$tmp/relocated"
python3 .github/ci/check-macos-layout.py "$tmp/relocated" --relocated
codesign --verify --strict "$tmp/relocated"
"$tmp/relocated"
echo "Native relocated PIE probe passed with CoreFoundation"
