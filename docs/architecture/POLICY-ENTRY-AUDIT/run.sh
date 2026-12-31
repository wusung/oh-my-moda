#!/usr/bin/env bash
# 用法：[PROBE=probe2.py] run.sh <ommd 執行檔> <輸出目錄> <路徑…>；每條路徑一個隔離、斷網的沙盒，前景執行，100 秒上限。
set -euo pipefail
probe=${PROBE:-probe.py}; here=$(cd "$(dirname "$0")" && pwd); exe=$(readlink -f "$1"); out=$(readlink -f "$2"); shift 2
printf '%s\n' "$@" | xargs -P 4 -I{} timeout -k 5 100 bwrap --unshare-all --die-with-parent --clearenv \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 --symlink usr/bin /bin --tmpfs /etc \
  --proc /proc --dev /dev --tmpfs /tmp --tmpfs /work --ro-bind "$exe" /ommd --ro-bind "$here/$probe" /probe.py \
  --bind "$out" /out /usr/bin/python3 -B /probe.py {} /out/{}.txt
