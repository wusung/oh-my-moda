#!/usr/bin/env bash
set -u
D=/home/ubuntu/Workspace/ommd-sandbox/d257
env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$D/home" LANG=C.UTF-8 SHELL=/bin/bash \
  "$D/.venv/bin/python" -I -B "$D/probe2.py" "$D/sb" "$D/ommd-sc" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance D-257
