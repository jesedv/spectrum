#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== install cli =="
cargo build --release -p spectrum-cli

CLI=target/release/spectrum-cli
echo "== bench: pitch on 3s synthetic tone =="
python3 - "$CLI" <<'PY'
import struct, math, subprocess, sys, tempfile, os
sr = 44100
n = sr * 3
samples = [0.7 * math.sin(2 * math.pi * 440 * i / sr) for i in range(n)]
data = b"".join(struct.pack("<h", int(s * 32767)) for s in samples)
wav = b"RIFF" + struct.pack("<I", 36 + len(data)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, sr, sr * 2, 2, 16) + b"data" + struct.pack("<I", len(data)) + data
with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as f:
    f.write(wav)
    path = f.name
import time
t0 = time.perf_counter()
r = subprocess.run([sys.argv[1], "pitch", "--input", path, "--json", "/tmp/opencode/bench-pitch.json"], capture_output=True)
t1 = time.perf_counter()
print(f"pitch (3s @44.1k): {(t1-t0)*1000:.0f} ms  rc={r.returncode}")
os.unlink(path)
PY
