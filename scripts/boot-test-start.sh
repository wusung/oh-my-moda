#!/usr/bin/env bash
# 開啟 boot-test tab 跑一輪自舉測試（使用者 2026-12-05：測完關 tab；lead 通知 release 後才重開）。
# 由 lead 在整合 PASS、部署完成後執行：bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-test-start.sh
# 測完由推進器（pump.sh 規則 9）在報告 docs/bootstrap/probe-<部署hash>.md commit 後自動關 tab。
# 用法：boot-test-start.sh [交接單檔名]（預設 BOOT-PROBE-boottest.md 自舉測試；USAGE-PROBE-boottest.md＝docs/usage.md 教學實測）
# 最後一行：BOOT-TEST STARTED <pane> | BOOT-TEST SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
HO=${1:-BOOT-PROBE-boottest.md}
[ -f "$HANDOFF_DIR/$HO" ] || { echo "BOOT-TEST SKIP 交接單不存在：$HANDOFF_DIR/$HO"; exit 1; }
H=$(jq -r .hash ~/.local/state/oh-my-moda/deployed.json 2>/dev/null)
[ -n "$H" ] && [ "$H" != null ] || { echo "BOOT-TEST SKIP 讀不到 deployed.json 的部署 hash"; exit 0; }
[ "$HO" = BOOT-PROBE-boottest.md ] && git -C $ROOT cat-file -e "main:docs/bootstrap/probe-$H.md" 2>/dev/null && { echo "BOOT-TEST SKIP 部署 $H 已測過（docs/bootstrap/probe-$H.md）"; exit 0; }
herdr tab list --workspace $WS | jq -e '.result.tabs[]|select(.label=="boot-test")' >/dev/null && { echo "BOOT-TEST SKIP boot-test tab 已存在（測試進行中）"; exit 0; }
mkdir -p /home/ubuntu/Workspace/ommd-sandbox
pane=$(herdr tab create --workspace $WS --label boot-test --cwd /home/ubuntu/Workspace/ommd-sandbox --no-focus | jq -r .result.root_pane.pane_id)
[ -n "$pane" ] && [ "$pane" != null ] || { echo "BOOT-TEST SKIP 建立 tab 失敗"; exit 1; }
herdr pane run "$pane" moda >/dev/null
for _ in $(seq 1 40); do [ "$(status_of "$pane")" = idle ] && break; sleep 3; done
herdr agent prompt "$pane" "請執行 $HANDOFF_DIR/$HO（本輪部署 $H）" >/dev/null || { echo "BOOT-TEST SKIP 派工失敗（pane $pane）"; exit 1; }
touch "$COORD/.boot-test-started"   # pump 規則 9：此時間之後有新的 probe 報告 commit 就關 tab
log boot-test "start $pane for deploy $H（$HO）"
echo "BOOT-TEST STARTED $pane（部署 $H）"
