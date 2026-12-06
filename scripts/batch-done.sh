#!/usr/bin/env bash
# platform 批次 PASS 後部署（使用者 2026-12-05：「沒問題就交給 platform 部署」）。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh <batch id> [--test-fail]
# 前提：批次分支已 ff 合入 develop（develop 頭＝batch-<id> 頭）。記錄「develop @ <hash> 已由批次完整測過」，
# 再執行 integrate.sh：integrate.sh 部署前一律自己重跑 build＋test（使用者 2026-12-06，不採信批次的已測標記），通過才合回 main 並部署。最後一行為 integrate.sh 的結果。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
id=${1:?用法：batch-done.sh <batch id>}
d=$(git -C $ROOT rev-parse --short develop)
b=$(git -C $ROOT rev-parse --short "batch-$id" 2>/dev/null || true)
if [ -n "$b" ] && [ "$b" != "$d" ]; then echo "BATCH-DONE FAIL develop（$d）不是 batch-$id 的頭（$b）：先 git -C $DEV merge --ff-only batch-$id"; exit 1; fi
# 2026-12-06 起 test 在合入 develop 後才跑：有 test／驗收沒過 → 記錄這版 develop 不整合、不部署，等修正的批次
if [ "${2:-}" = --test-fail ]; then
  echo "$d BATCH-$id" > "$COORD/.develop-test-fail"
  log batch "BATCH-$id：develop @ $d 的 test／驗收沒過，不整合；等 swe 修正後下一輪批次"
  echo "BATCH-DONE TEST-FAIL develop @ $d 不整合"; exit 0
fi
echo "$d BATCH-$id" > "$COORD/.batch-tested"
log batch "BATCH-$id 完成，develop @ $d 已測 → integrate.sh"
bash "$ROOT/scripts/integrate.sh"
