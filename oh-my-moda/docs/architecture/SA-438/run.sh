#!/usr/bin/env bash
# 用法：run.sh <script.py> [managed 目錄]
H=/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-438; CC=$(readlink -f /home/ubuntu/.local/share/claude/versions/2.1.358)
etc=(); for f in passwd group nsswitch.conf hosts ld.so.cache ld.so.conf ld.so.conf.d alternatives localtime ssl; do [ -e /etc/$f ] && etc+=(--ro-bind /etc/$f /etc/$f); done
[ -n "$2" ] && etc+=(--ro-bind "$2" /etc/claude-code)
exec bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr --tmpfs /etc "${etc[@]}" --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$CC" /tmp/claude-bin --ro-bind $H/lib.py /tmp/probe/lib.py --ro-bind $H/$1 /tmp/probe/main.py --remount-ro /etc --remount-ro / /usr/bin/python3 -I -u /tmp/probe/main.py /tmp/claude-bin </dev/null
