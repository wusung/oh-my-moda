#!/bin/bash
# 用法：run.sh  （輸出 out.txt；需要 bwrap、tmux、CC 2.1.358、已安裝的 ommd）
H=$(dirname "$(readlink -f "$0")")
CC=$(readlink -f "$HOME/.local/share/claude/versions/2.1.358"); OM=$(readlink -f "$HOME/.cargo/bin/ommd")
timeout 400 bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr --ro-bind /etc /etc --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$CC" /tmp/claude-bin --ro-bind "$OM" /tmp/ommd --ro-bind "$H/probe.py" /tmp/probe.py --remount-ro / /usr/bin/python3 -u -I /tmp/probe.py /tmp/claude-bin /tmp/ommd </dev/null
