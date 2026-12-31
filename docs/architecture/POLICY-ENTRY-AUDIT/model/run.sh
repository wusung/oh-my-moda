#!/bin/bash
# run.sh <情境…>；/etc 是拋棄式目錄，不碰真實 /etc
B=$(dirname "$(readlink -f "$0")"); E=$(mktemp -d "$B/etc.XXXX"); mkdir "$E/oh-my-moda"; echo "u:x:$(id -u):$(id -g)::/tmp:/bin/sh" > "$E/passwd"
timeout 280 bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr --bind "$E" /etc --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
  --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$(readlink -f ~/.cargo/bin/ommd)" /opt/ommd --ro-bind "$B/probe.py" /opt/probe.py /usr/bin/python3 -I -u /opt/probe.py "$@" </dev/null 2>&1
rm -r "$E"
