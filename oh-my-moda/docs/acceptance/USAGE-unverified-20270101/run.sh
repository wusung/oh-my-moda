#!/usr/bin/env bash
# D-257 探針執行器：清空環境、假 HOME、127.0.0.1 stub；ommd 由 seccomp_exec.py 依 QA_SECCOMP 包裝。
set -u
D=/home/ubuntu/Workspace/ommd-sandbox/d257
printf '#!/bin/sh\nexec %s/.venv/bin/python -I -B %s/seccomp_exec.py "${QA_SECCOMP:-none}" /home/ubuntu/.cargo/bin/ommd "$@"\n' "$D" "$D" > "$D/ommd-sc"
chmod +x "$D/ommd-sc"
mkdir -p "$D/sb" "$D/home"
env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$D/home" LANG=C.UTF-8 SHELL=/bin/bash \
  "$D/.venv/bin/python" -I -B "$D/probe.py" "$D/sb" "$D/ommd-sc" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance D-257
