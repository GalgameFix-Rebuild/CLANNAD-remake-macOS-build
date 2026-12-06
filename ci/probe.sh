#!/usr/bin/env bash
set -euo pipefail

printf 'Probe revision: '; git rev-parse HEAD
test "$(uname -s)" = Darwin
test "$(uname -m)" = arm64
sw_vers
xcrun clang --version
printf 'Memory bytes: '; sysctl -n hw.memsize
df -h .
system_profiler SPDisplaysDataType SPAudioDataType
for name in rustc cargo node python3 ffmpeg ffprobe; do
  if command -v "$name" >/dev/null 2>&1; then
    printf '%s: ' "$name"
    "$name" --version 2>/dev/null | sed -n '1p' || true
  else
    printf '%s: not installed\n' "$name"
  fi
done

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cat > "$tmp/metal.swift" <<'SWIFT'
import Foundation
import Metal
guard let device = MTLCreateSystemDefaultDevice(),
      let queue = device.makeCommandQueue(),
      let command = queue.makeCommandBuffer() else {
    print("METAL_PROBE=FAIL (no usable device/queue)")
    exit(2)
}
let descriptor = MTLTextureDescriptor.texture2DDescriptor(
    pixelFormat: .rgba8Unorm, width: 4, height: 4, mipmapped: false)
descriptor.usage = [.renderTarget, .shaderRead]
descriptor.storageMode = .shared
guard let texture = device.makeTexture(descriptor: descriptor) else {
    print("METAL_PROBE=FAIL (texture)")
    exit(3)
}
let pass = MTLRenderPassDescriptor()
pass.colorAttachments[0].texture = texture
pass.colorAttachments[0].loadAction = .clear
pass.colorAttachments[0].storeAction = .store
pass.colorAttachments[0].clearColor = MTLClearColorMake(1, 0, 0, 1)
guard let encoder = command.makeRenderCommandEncoder(descriptor: pass) else {
    print("METAL_PROBE=FAIL (render encoder)")
    exit(4)
}
encoder.endEncoding()
command.commit()
command.waitUntilCompleted()
guard command.status == .completed else {
    print("METAL_PROBE=FAIL (command status \(command.status.rawValue))")
    exit(5)
}
var bytes = [UInt8](repeating: 0, count: 64)
bytes.withUnsafeMutableBytes { buffer in
    texture.getBytes(buffer.baseAddress!, bytesPerRow: 16,
                     from: MTLRegionMake2D(0, 0, 4, 4), mipmapLevel: 0)
}
// Explicitly typed, independent comparisons avoid Swift's type-checker
// complexity limit reached by a long closure over untyped integer literals.
for pixel in 0..<16 {
    let offset: Int = pixel * 4
    let r: UInt8 = bytes[offset]
    let g: UInt8 = bytes[offset + 1]
    let b: UInt8 = bytes[offset + 2]
    let a: UInt8 = bytes[offset + 3]
    guard r == UInt8.max else { print("METAL_PROBE=FAIL (red)"); exit(6) }
    guard g == 0 else { print("METAL_PROBE=FAIL (green)"); exit(6) }
    guard b == 0 else { print("METAL_PROBE=FAIL (blue)"); exit(6) }
    guard a == UInt8.max else { print("METAL_PROBE=FAIL (alpha)"); exit(6) }
}
print("METAL_PROBE=PASS device=\(device.name), actual render + pixel readback")
SWIFT
metal=FAIL
if xcrun swift "$tmp/metal.swift"; then metal=PASS; fi

audio=UNAVAILABLE
if command -v python3 >/dev/null && command -v afplay >/dev/null; then
    python3 - "$tmp/tone.wav" <<'PY'
import math, struct, sys, wave
with wave.open(sys.argv[1], "wb") as out:
    out.setparams((1, 2, 48000, 0, "NONE", "not compressed"))
    out.writeframes(b"".join(struct.pack("<h", round(1000 * math.sin(2 * math.pi * 440 * i / 48000))) for i in range(12000)))
PY
    if afplay "$tmp/tone.wav"; then audio=LOCAL_PLAYBACK_PASS; else audio=FAIL; fi
fi
echo "AUDIO_PROBE=$audio (VNC audio transmission not verified)"

vorbis=UNAVAILABLE
if command -v ffmpeg >/dev/null && command -v ffprobe >/dev/null; then
    if ffmpeg -nostdin -hide_banner -loglevel error -f lavfi \
        -i anullsrc=r=48000:cl=stereo -t 0.25 -c:a libvorbis -q:a 6 "$tmp/silence.ogg" \
        && test "$(ffprobe -v error -select_streams a:0 -show_entries stream=codec_name -of default=nw=1:nk=1 "$tmp/silence.ogg")" = vorbis \
        && ffmpeg -nostdin -v error -xerror -i "$tmp/silence.ogg" -f null -; then
        vorbis=PASS
    else
        vorbis=FAIL
    fi
fi
echo "VORBIS_PROBE=$vorbis"

# Exercise the actual Darwin APIs used for transactional import and
# record locking, with only newly generated private fixture directories.
mkdir "$tmp/fs-fixture"
cat > "$tmp/fs-probe.c" <<'C'
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <errno.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/file.h>
#include <sys/wait.h>

static void check(int ok, const char *stage) {
    if (!ok) { fprintf(stderr, "DARWIN_FS_PROBE=FAIL (%s): %s\n", stage, strerror(errno)); exit(1); }
}
static void put(const char *path, const char *value) {
    FILE *fp = fopen(path, "wb");
    check(fp != NULL, "open fixture");
    check(fwrite(value, 1, 3, fp) == 3, "write fixture");
    check(fclose(fp) == 0, "close fixture");
}
static void verify_fd(int fd, const char *value) {
    char data[3];
    check(fd >= 0 && read(fd, data, 3) == 3, "read fixture");
    check(memcmp(data, value, 3) == 0, "verify fixture");
    check(close(fd) == 0, "close reader");
}
static void verify(const char *path, const char *value) {
    verify_fd(open(path, O_RDONLY), value);
}
int main(int argc, char **argv) {
    check(argc == 2 && chdir(argv[1]) == 0, "private fixture dir");
    check(mkdir("stage", 0700) == 0, "first stage");
    put("stage/marker", "old");
    check(renameatx_np(AT_FDCWD,"stage",AT_FDCWD,"current",RENAME_EXCL) == 0, "first RENAME_EXCL");
    verify("current/marker", "old");
    int old = open("current/marker", O_RDONLY);
    check(old >= 0, "old open reader");
    check(mkdir("stage", 0700) == 0, "replacement stage");
    put("stage/marker", "new");
    check(renameatx_np(AT_FDCWD,"stage",AT_FDCWD,"current",RENAME_EXCL) == -1, "reject overwrite");
    verify("current/marker","old");
    check(renameatx_np(AT_FDCWD,"stage",AT_FDCWD,"current",RENAME_SWAP) == 0, "RENAME_SWAP");
    verify("current/marker","new");
    verify("stage/marker","old");
    verify_fd(old,"old");
    int lock = open("record.lock",O_CREAT|O_RDWR,0600);
    check(lock >= 0 && flock(lock,LOCK_EX|LOCK_NB)==0,"first record lock");
    pid_t pid = fork();
    check(pid >= 0, "fork");
    if (pid == 0) {
        close(lock);
        int second = open("record.lock",O_RDWR);
        if (second < 0) _exit(2);
        int rc = flock(second,LOCK_EX|LOCK_NB);
        int saved = errno;
        close(second);
        _exit(rc == -1 && (saved == EWOULDBLOCK || saved == EAGAIN) ? 0 : 3);
    }
    int status = 0;
    check(waitpid(pid,&status,0)==pid && WIFEXITED(status) && WEXITSTATUS(status)==0,"second process excluded");
    check(flock(lock,LOCK_UN)==0 && close(lock)==0,"release record lock");
    lock = open("record.lock",O_RDWR);
    check(lock >= 0 && flock(lock,LOCK_EX|LOCK_NB)==0,"acquire after release");
    check(close(lock)==0,"close final lock");
    puts("DARWIN_FS_PROBE=PASS RENAME_EXCL, RENAME_SWAP, old reader, cross-process flock");
    return 0;
}
C
fs_probe=FAIL
if xcrun clang -arch arm64 -Wall -Wextra "$tmp/fs-probe.c" -o "$tmp/fs-probe"     && "$tmp/fs-probe" "$tmp/fs-fixture"; then
    fs_probe=PASS
fi
echo "NATIVE_ARM64=PASS METAL_PROBE=$metal AUDIO_PROBE=$audio VORBIS_PROBE=$vorbis DARWIN_FS_PROBE=$fs_probe"
echo "No game resources, binaries or artifacts produced. Physical Mac equivalence not established."
# A missing/failed Metal device is an explicit diagnostic failure.
test "$metal" = PASS
test "$fs_probe" = PASS
