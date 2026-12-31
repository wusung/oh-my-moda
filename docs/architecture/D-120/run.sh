#!/usr/bin/env bash
# 用法：run.sh <ommd 執行檔> <含 pyte 的 site-packages> <輸出目錄> <情境…>；每個情境一個隔離、斷網的沙盒，前景執行，90 秒上限。
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); exe=$(readlink -f "$1"); site=$(readlink -f "$2"); out=$(readlink -f "$3"); shift 3
printf '%s\n' "$@" | xargs -P 4 -I{} timeout -k 5 90 bwrap --unshare-all --die-with-parent --clearenv \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 --symlink usr/bin /bin --tmpfs /etc \
  --proc /proc --dev /dev --tmpfs /tmp --tmpfs /work --ro-bind "$exe" /ommd --ro-bind "$site" /site --ro-bind "$here/probe.py" /probe.py \
  --bind "$out" /out /usr/bin/python3 -B /probe.py {} /out/{}.txt
