#!/usr/bin/env bash
# platform 批次 PASS 後部署（使用者 2026-12-05：「沒問題就交給 platform 部署」）。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh <batch id>
# 前提：批次分支已 ff 合入 develop（develop 頭＝batch-<id> 頭）。記錄「develop @ <hash> 已由批次完整測過」，
# 再執行 integrate.sh：快照與測過的 develop 程式碼相同時不重測，直接合回 main 並部署。最後一行為 integrate.sh 的結果。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
id=${1:?用法：batch-done.sh <batch id>}
d=$(git -C $ROOT rev-parse --short develop)
b=$(git -C $ROOT rev-parse --short "batch-$id" 2>/dev/null || true)
if [ -n "$b" ] && [ "$b" != "$d" ]; then echo "BATCH-DONE FAIL develop（$d）不是 batch-$id 的頭（$b）：先 git -C $DEV merge --ff-only batch-$id"; exit 1; fi
echo "$d BATCH-$id" > "$COORD/.batch-tested"
log batch "BATCH-$id 完成，develop @ $d 已測 → integrate.sh"
bash "$ROOT/scripts/integrate.sh"
