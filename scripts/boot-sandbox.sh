#!/usr/bin/env bash
# 自舉測試用沙盒：從本機 main 複製一份獨立的 repo（獨立 .git、移除 remote），
# 讓 ommd 在裡面改檔、跑 cargo、commit，不會碰到主 working tree、develop 或其他 worktree。
# 用法：boot-sandbox.sh            → 建立新沙盒，最後一行印出路徑
#       boot-sandbox.sh --clean    → 刪除 7 天前的舊沙盒
set -euo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
BASE=/home/ubuntu/Workspace/ommd-sandbox
mkdir -p "$BASE"
if [ "${1:-}" = --clean ]; then
  find "$BASE" -mindepth 1 -maxdepth 1 -type d -mtime +7 -print -exec rm -rf {} +
  exit 0
fi
d=$BASE/$(date +%Y%m%d-%H%M%S)
git clone -q --no-hardlinks --branch main "$ROOT" "$d"
git -C "$d" remote remove origin          # 沙盒內 push/fetch 無處可去
git -C "$d" switch -q -c probe
echo "SANDBOX $d（main @ $(git -C "$d" rev-parse --short HEAD)）"
