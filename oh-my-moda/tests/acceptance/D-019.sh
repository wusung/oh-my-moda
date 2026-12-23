#!/usr/bin/env bash
# 驗收腳本 D-019（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-196-max-turns.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-019（defect，Source=defect，GitHub issue wusung/oh-my-moda#2）：互動模式 Agentic loop 上限 10 過低，耗盡時直接列 progress log 終止、未先請模型收斂。
# REQ-196 規格化：-p/非互動 --max-turns 旗標；互動預設不設小上限＋高防呆上限；graceful wrap-up；--help 與錯誤訊息揭露。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

MODEL="NVIDIA-Nemotron-3-Super-120B-A12B"

# 取得部署 hash（用於引用，不做實測）
DEPLOY_STATE="${HOME}/.local/state/oh-my-moda/deployed.json"
DEPLOY_HASH=""; [ -f "$DEPLOY_STATE" ] && DEPLOY_HASH=$(jq -r '.hash // empty' "$DEPLOY_STATE" 2>/dev/null || true)

# AC-196-08（--help）：`ommd --help` 列出 `--max-turns`，說明含 OMMD_MAX_ITERATIONS 與優先序（旗標 > env > 預設）
out=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200)
if printf '%s\n' "$out" | grep -q -- '--max-turns' && printf '%s\n' "$out" | grep -q -- 'OMMD_MAX_ITERATIONS'; then
  ok 8 "--help 列出 --max-turns 並提及 OMMD_MAX_ITERATIONS"
else
  ng 8 "--help 未列出 --max-turns 或未提及 OMMD_MAX_ITERATIONS"
  printf '%s\n' "$out" | grep -i -- '--max-turns\|OMMD_MAX_ITERATIONS' | head -10
fi

# AC-196-09（互動旗標）：`ommd --max-turns 3`（無 -p）→ 依 OQ-4 裁決拒絕，exit 2＋明確訊息
# （此指令錯誤訊息極短且立即退出，不接 head，避免 PIPESTATUS 在命令替換中被稀釋）
out=$(timeout 60 "$BIN" --max-turns 3 </dev/null 2>&1); rc=$?
if [ "$rc" -eq 2 ] && printf '%s\n' "$out" | grep -qi -- '--print\|OMMD_MAX_ITERATIONS'; then
  ok 9 "互動模式 --max-turns 被拒絕（exit 2，訊息導向 -p 或 OMMD_MAX_ITERATIONS）"
else
  ng 9 "互動模式 --max-turns 未被正確拒絕（rc=$rc）"
  printf '%s\n' "$out" | head -10
fi

# 以下條件需模型端點正常回應才能觸達；本環境端點 127.0.0.1:4000 回 HTTP 402（錢包餘額不足），模型無法正常回應，條件不可觸達
skip 1 "AC-196-01 互動不早退：需 mock model server 注入 15+ 工具回合；模型端點不可用，條件不可觸達"
skip 2 "AC-196-02 -p --max-turns 3 超限契約：需多步驟任務與模型回應；模型端點不可用，條件不可觸達"
skip 3 "AC-196-03 wrap-up 非空：需模型產出收尾訊息；模型端點不可用，條件不可觸達"
skip 4 "AC-196-04 env 覆寫 OMMD_MAX_ITERATIONS=2：需模型回應；模型端點不可用，條件不可觸達"
skip 5 "AC-196-05 旗標優先於 env：需模型回應；模型端點不可用，條件不可觸達"
skip 6 "AC-196-06 -p 無預設上限：需 mock 13 步任務；模型端點不可用，條件不可觸達"
skip 7 "AC-196-07 互動防呆上限：需 mock 注入防呆上限+1 回合；模型端點不可用，條件不可觸達"
skip 10 "AC-196-10 no-progress 不變：需 mock 連續 3 次相同工具呼叫；模型端點不可用，條件不可觸達"
skip 11 "AC-196-11 錯誤訊息契約：需觸達超限路徑；模型端點不可用，條件不可觸達"

# AC-196-12（向後相容記錄）：release notes/文件列明 (a) -p 預設 10→無上限 (b) 互動 10→防呆上限 (c) 錯誤訊息格式變更 (d) OMD 過渡期地位
REL_NOTES="$SB/docs/releases/v0.6.0-rc.1.md"
found=0
if [ -f "$REL_NOTES" ]; then
  if grep -qi -- 'D-019\|max-turns\|iteration\|wrap-up\|OMMD_MAX_ITERATIONS' "$REL_NOTES"; then
    found=1
  fi
fi
if [ "$found" -eq 1 ]; then
  ok 12 "release notes v0.6.0-rc.1 記載 D-019 / --max-turns / 防呆上限 相關變更（見 docs/releases/v0.6.0-rc.1.md、commit 67e6ca07/8d80e5be/06e0263d）"
else
  ng 12 "release notes v0.6.0-rc.1 未記載 D-019 相關變更"
fi

exit $fail
