#!/bin/bash
set -euo pipefail

# KaaL File Explorer — Reproducible CPU, RAM, Startup & 50,000-File Directory Benchmark
# Measures KaaL File Explorer side-by-side against installed Linux file managers on the same host.

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
KAAL_BIN="${KAAL_BIN:-$ROOT_DIR/target/release/kaaal-file-explorer}"
BENCH_DIR="/tmp/kaal_bench_50k"
FILE_COUNT="${FILE_COUNT:-50000}"

if [ ! -x "$KAAL_BIN" ]; then
    echo "Release binary not found at $KAAL_BIN. Building..."
    cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml"
fi

echo "=== System Environment ==="
echo "OS:       $(grep PRETTY_NAME /etc/os-release 2>/dev/null | cut -d= -f2- | tr -d '\"')"
echo "Kernel:   $(uname -sr)"
echo "CPU:      $(lscpu | awk -F: '/Model name/{print $2}' | xargs) ($(nproc) threads)"
echo "Display:  ${XDG_SESSION_TYPE:-wayland} (${WAYLAND_DISPLAY:-unset})"
echo "Binary:   $KAAL_BIN ($(du -h "$KAAL_BIN" | awk '{print $1}'))"
echo ""

echo "=== Preparing $FILE_COUNT-file test directory ($BENCH_DIR) ==="
rm -rf "$BENCH_DIR"
mkdir -p "$BENCH_DIR"
python3 - << PY
import os
d = "$BENCH_DIR"
n = int("$FILE_COUNT")
for i in range(n):
    open(f"{d}/item_{i:05d}.txt", "wb").close()
print(f"Created {n} files in {d}")
PY

measure_proc() {
    local label="$1"
    local logfile="$2"
    shift 2

    python3 - "$label" "$logfile" "$@" << 'PY'
import os, subprocess, sys, time

label = sys.argv[1]
logfile = sys.argv[2]
cmd = sys.argv[3:]
hz = os.sysconf(os.sysconf_names["SC_CLK_TCK"])

def read_stat(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            parts = f.read().rsplit(")", 1)[1].split()
        utime = int(parts[11])
        stime = int(parts[12])
        with open(f"/proc/{pid}/status") as sf:
            rss_kb = 0
            for line in sf:
                if line.startswith("VmRSS:"):
                    rss_kb = int(line.split()[1])
                    break
        return utime + stime, rss_kb / 1024.0
    except Exception:
        return None, None

env = os.environ.copy()
env.setdefault("QT_QPA_PLATFORM", "wayland")
t0 = time.monotonic()
with open(logfile, "w") as lf:
    proc = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT, env=env)

# Detect both QML ready marker (if present) and CPU settle time (objective across any GUI toolkit)
qml_ready_ms = None
settle_ms = None
prev_cpu, _ = read_stat(proc.pid)
prev_t = t0
low_ticks = 0

deadline = t0 + 15.0
while time.monotonic() < deadline:
    time.sleep(0.10)
    now = time.monotonic()
    if qml_ready_ms is None:
        try:
            if "QML loaded and window instantiated" in open(logfile, errors="ignore").read():
                qml_ready_ms = (now - t0) * 1000.0
        except Exception:
            pass
    cur_cpu, _ = read_stat(proc.pid)
    if cur_cpu is not None and prev_cpu is not None:
        inst_pct = ((cur_cpu - prev_cpu) / hz) / max(0.01, now - prev_t) * 100.0
        if (now - t0) >= 0.40 and inst_pct < 3.0:
            low_ticks += 1
            if low_ticks >= 3 and settle_ms is None:
                settle_ms = (now - t0 - 0.30) * 1000.0
                break
        else:
            low_ticks = 0
    prev_cpu = cur_cpu
    prev_t = now

if settle_ms is None:
    settle_ms = (time.monotonic() - t0) * 1000.0

# Measure 4s steady idle CPU% and RSS
cpu0, rss0 = read_stat(proc.pid)
tw0 = time.monotonic()
time.sleep(4.0)
cpu1, rss1 = read_stat(proc.pid)
tw1 = time.monotonic()

cpu_pct = 0.0
if cpu0 is not None and cpu1 is not None and tw1 > tw0:
    cpu_pct = ((cpu1 - cpu0) / hz) / (tw1 - tw0) * 100.0

proc.terminate()
try:
    proc.wait(timeout=3)
except subprocess.TimeoutExpired:
    proc.kill()

rss_mb = rss1 if rss1 is not None else (rss0 or 0.0)
qml_str = f"{qml_ready_ms:5.0f} ms" if qml_ready_ms is not None else "    n/a "
print(f"{label:36s} | QML Ready: {qml_str} | Load+Settle: {settle_ms:6.0f} ms | Idle RSS: {rss_mb:6.1f} MB | Idle CPU (4s): {cpu_pct:5.2f}%")
PY
}

echo ""
echo "=== Live Measurements (Wayland: ${WAYLAND_DISPLAY:-unset}) ==="
measure_proc "KaaL Explorer (Home, Lazy Studio)" /tmp/kaal_bench_home.log "$KAAL_BIN" --path "$HOME" --no-sharing
measure_proc "KaaL Explorer (Home + LAN Airdrop)" /tmp/kaal_bench_airdrop.log "$KAAL_BIN" --path "$HOME"
measure_proc "KaaL Explorer (50,000 files dir)" /tmp/kaal_bench_50k.log "$KAAL_BIN" --path "$BENCH_DIR" --no-sharing

if command -v dolphin >/dev/null 2>&1; then
    measure_proc "KDE Dolphin (Home, new instance)" /tmp/dolphin_bench_home.log dolphin --new-window "$HOME"
    measure_proc "KDE Dolphin (50,000 files dir)" /tmp/dolphin_bench_50k.log dolphin --new-window "$BENCH_DIR"
fi

rm -rf "$BENCH_DIR" /tmp/kaal_bench_*.log /tmp/dolphin_bench_*.log
echo ""
"$KAAL_BIN" --bench-io
echo ""
echo "Benchmark completed cleanly."
