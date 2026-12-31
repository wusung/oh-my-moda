#!/usr/bin/env bash
# 用法：run.sh <ommd 執行檔> <輸出檔>。環境變數清空、HOME 為新目錄、端點只有本機 stub。
# 測試目錄不可放 /tmp：沙箱內 /tmp 可寫，與真實家目錄的情況不同。
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$(realpath "$1")
base=$(mktemp -d "$HOME/Workspace/ommd-sandbox/sandbox-hide.XXXXXX"); trap 'rm -rf -- "$base"' EXIT
mkdir "$base/bin"; ln -s "$bin" "$base/bin/ommd"
env -i PATH="$base/bin:/usr/bin:/bin" HOME="$base" LANG=C.UTF-8 timeout 280 /usr/bin/python3 -I "$here/probe.py" "$base" 2>&1 | sed "s#$base#<base>#g" | tee "$2"
