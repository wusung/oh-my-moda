#!/usr/bin/env bash
# 驗收腳本 SA-060-swe-ommd-verify-fail（REQ：無，defect；條件取自 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-verify-fail.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

# 1 cargo check --workspace 通過（swe 過程性條件；不在主 repo 跑 cargo）
skip 1 "過程性條件，未黑箱；git 證據見驗收檔"
# 2 已 commit 所有變更（swe 過程性條件）
skip 2 "過程性條件，未黑箱；git 證據見驗收檔"
# 3 已寫 handoff/SA-060-swe-ommd-verify-fail-merge-platform.md（swe 過程性條件）
skip 3 "過程性條件，未黑箱；git 證據見驗收檔"

# 4 ommd 內部 grep 不再對 'Ultrareview {' 產生 regex parse error
D="$SB/sa060-acc"; rm -rf "$D"; mkdir -p "$D"
printf 'line one\nstruct Ultrareview { id: u32 }\nline three\n' > "$D/ultra.txt"
LOG="$D/run.jsonl"
PROMPT="使用 Grep 工具，pattern 參數必須完全等於字面字串 'Ultrareview {'（不要跳脫、不要改寫），path 為 sa060-acc/ultra.txt。回報 Grep 工具的原始結果，包括任何錯誤訊息。"
got=0
for try in 1 2; do
  timeout 120 "$BIN" -p --output-format stream-json --tools Grep --permission-mode bypassPermissions --max-turns 4 "$PROMPT" </dev/null >"$LOG" 2>"$D/err.log"
  rc=$?
  # 找出 pattern 完全等於 'Ultrareview {' 的 grep tool_use id
  id=$(jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use" and (.name|ascii_downcase)=="grep" and .input.pattern=="Ultrareview {") | .id' "$LOG" 2>/dev/null | head -1)
  [ -n "$id" ] && { got=1; break; }
  echo "第 $try 次未觀察到 pattern='Ultrareview {' 的 grep 呼叫（rc=$rc），重試"
done
if [ $got -eq 0 ]; then
  ng 4 "模型未以字面 pattern 'Ultrareview {' 呼叫 Grep，無法判定"; head -c 2000 "$LOG"; echo
else
  res=$(jq -c --arg id "$id" 'select(.type=="user") | .message.content[]? | select(.type=="tool_result" and .tool_use_id==$id)' "$LOG")
  echo "tool_result: $res"
  if grep -qiE 'regex parse error|unclosed counted repetition' "$LOG" "$D/err.log"; then
    ng 4 "輸出含 regex parse error／unclosed counted repetition"
  elif jq -e '.is_error==false' <<<"$res" >/dev/null && grep -q 'ultra.txt:2:struct Ultrareview { id: u32 }' <<<"$res"; then
    ok 4 "Grep pattern='Ultrareview {' is_error=false，命中 ultra.txt:2，無 regex parse error"
  else
    ng 4 "tool_result 非成功或未命中第 2 行"
  fi
fi
exit $fail
