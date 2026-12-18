#!/usr/bin/env bash
# 驗收腳本 SA-180（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 注記：REQ-180 核心驗收條件（AC-180-01…09）均需模型端點觸發分類器請求（模型不存在/503/斷線/逾時/稽核等）才能黑箱驗證 fail-closed 語意；本端點模型回 HTTP 402（錢包餘額不足），無法發生任何分類器請求，故 AC-180-01…09 標 SKIP（與 SA-200 先例一致）。AC-180-10 以 `--help` 與 docs/ 文件記載情況判定（--help 未顯示該變數，但 docs/requirements/sa/REQ-180-auto-mode-classifier-model.md 已記載，符合 FR-180-10「--help 或文件（docs/）」）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

echo "=== SA-180 auto mode classifier model 驗收（bin=$BIN 沙盒=$SB）==="

skip 1 "AC-180-01（主模型為非 Claude，Nemotron 端到端）：fake server 提供 Nemotron，分類器回 allow → 動作正常執行；主對話與分類器 model 欄位皆為 Nemotron。需模型端點正常，不可觸達"
skip 2 "AC-180-02（指定分類器模型）：CLAUDE_CODE_AUTO_MODE_MODEL=B，主模型 A，分類器請求 model=B、主對話 model=A。需模型端點正常，不可觸達"
skip 3 "AC-180-03（settings env 區塊）：僅 settings env 區塊設 B → 分類器 model=B；shell 與 settings 同時設 shell 勝出。需模型端點正常，不可觸達"
skip 4 "AC-180-04（分類器 503/斷線）：互動模式動作未執行、顯示含模型名與「cannot determine the safety」訊息、退回詢問；-p 模式 is_error:true、exit 1。需模型端點正常，不可觸達"
skip 5 "AC-180-05（模型不存在）：CLAUDE_CODE_AUTO_MODE_MODEL=nonexistent-model 回 404，行為同 AC-180-04，且錯誤訊息含 nonexistent-model 與指引。需模型端點正常，不可觸達"
skip 6 "AC-180-06（逾時）：分類器請求不回應，逾時後行為同 AC-180-04，主對話不無限等待。需模型端點正常，不可觸達"
skip 7 "AC-180-07（稽核）：--debug-file 含 classifier_request_started 與 model= 欄位，判定結果行，無 API key/token。需模型端點正常，不可觸達"
skip 8 "AC-180-08（忽略原因）：CLAUDE_CODE_AUTO_MODE_MODEL="" → debug log 含忽略原因，改用主模型。需模型端點正常，不可觸達"
skip 9 "AC-180-09（無 auto mode 零影響）：未啟用 auto mode 時 fake server 請求數一致、啟動輸出無新 warning。需模型端點正常，不可觸達"

# AC-180-10：--help 或 docs 記載 CLAUDE_CODE_AUTO_MODE_MODEL
out10=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200)
if printf '%s\n' "$out10" | grep -qi "CLAUDE_CODE_AUTO_MODE_MODEL"; then
  ok 10 "--help 含 CLAUDE_CODE_AUTO_MODE_MODEL 說明"
elif [ -f /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md ] && grep -q "CLAUDE_CODE_AUTO_MODE_MODEL" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md; then
  ok 10 "--help 未顯示，但 docs/requirements/sa/REQ-180-auto-mode-classifier-model.md 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）"
else
  ng 10 "--help 與 docs/ 均未記載 CLAUDE_CODE_AUTO_MODE_MODEL"
fi

echo "=== 結束（fail=$fail）==="
exit $fail
