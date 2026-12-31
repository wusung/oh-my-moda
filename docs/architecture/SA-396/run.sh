#!/usr/bin/env bash
# 用法：run.sh <claude 執行檔> <含 pyte 的 site-packages> <輸出目錄> [情境…]；每個情境一個隔離、斷網的沙盒，並行 4 個。
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); cc=$(readlink -f "$1"); site=$(readlink -f "$2"); out=$(readlink -f "$3"); shift 3
[ $# -gt 0 ] || set -- $(grep -oP "^ '\K[a-z-]+(?=':)" "$here/probe.py")
printf '%s\n' "$@" | xargs -P 4 -I{} timeout 60 bwrap --unshare-all --die-with-parent --clearenv \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 --symlink usr/bin /bin --ro-bind /etc/ssl /etc/ssl \
  --proc /proc --dev /dev --tmpfs /tmp --tmpfs /work --ro-bind "$cc" /cc --ro-bind "$site" /site --ro-bind "$here/probe.py" /probe.py \
  --bind "$out" /out /usr/bin/python3 -B /probe.py /cc {} /out/{}.txt
