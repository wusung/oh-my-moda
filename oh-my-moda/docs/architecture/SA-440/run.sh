#!/usr/bin/env bash
# 用法：run.sh <q1|q2|q3|q4>；根目錄唯讀，只有 /tmp（tmpfs）可寫，斷網
D=$(cd "$(dirname "$0")" && pwd); CC=$(readlink -f /home/ubuntu/.local/share/claude/versions/2.1.358)
timeout 420 bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr --ro-bind /etc /etc --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$CC" /tmp/claude-bin --ro-bind "$D/probe.py" /tmp/probe.py --remount-ro / /usr/bin/python3 -I /tmp/probe.py /tmp/claude-bin "$1" </dev/null
