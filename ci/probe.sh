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
guard stride(from: 0, to: bytes.count, by: 4).allSatisfy({
    bytes[$0] == 255 && bytes[$0+1] == 0 && bytes[$0+2] == 0 && bytes[$0+3] == 255
}) else {
    print("METAL_PROBE=FAIL (pixel readback)")
    exit(6)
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
echo "NATIVE_ARM64=PASS METAL_PROBE=$metal AUDIO_PROBE=$audio VORBIS_PROBE=$vorbis"
echo "No game resources, binaries or artifacts produced. Physical Mac equivalence not established."
# A missing/failed Metal device is an explicit diagnostic failure.
test "$metal" = PASS
