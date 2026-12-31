#!/bin/bash
# 用法: run.sh <probe.py> <輸出檔名>；輸出寫到本目錄 out/。沙盒：bwrap 斷網、根目錄唯讀、/tmp 為 tmpfs、假 HOME、假金鑰、loopback stub。
H=$(dirname "$(readlink -f "$0")"); CC=$(readlink -f /home/ubuntu/.local/share/claude/versions/2.1.358); mkdir -p "$H/out"
timeout ${T:-400} bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr --ro-bind /etc /etc --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$CC" /tmp/claude-bin --ro-bind "$H/$1" /tmp/probe.py --remount-ro / /usr/bin/python3 -u -I /tmp/probe.py /tmp/claude-bin </dev/null > "$H/out/$2" 2>&1
