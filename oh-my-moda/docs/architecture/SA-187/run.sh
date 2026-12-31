#!/usr/bin/bash
# run.sh <cases.json> <out> [managed.json]
H=$(dirname "$(readlink -f "$0")"); CC=$(readlink -f /home/ubuntu/.local/share/claude/versions/2.1.358)
ETC=(--ro-bind /etc /etc)
if [ -n "$3" ]; then ETC=(--tmpfs /etc --ro-bind /etc/passwd /etc/passwd --ro-bind /etc/group /etc/group --ro-bind /etc/ld.so.cache /etc/ld.so.cache --ro-bind /etc/hosts /etc/hosts --ro-bind /etc/nsswitch.conf /etc/nsswitch.conf --ro-bind /etc/alternatives /etc/alternatives --ro-bind "$H/$3" /etc/claude-code/managed-settings.json); fi
timeout 700 bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr "${ETC[@]}" --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$CC" /tmp/claude-bin --ro-bind "$H/probe3.py" /tmp/probe.py --ro-bind "$H/$1" /tmp/cases.json --remount-ro / /usr/bin/python3 -u -I /tmp/probe.py /tmp/claude-bin </dev/null > "$H/out/$2" 2>&1
