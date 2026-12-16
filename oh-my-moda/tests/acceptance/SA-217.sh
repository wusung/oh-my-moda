#!/usr/bin/env bash
# 驗收腳本 SA-217（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-217-agent-prompt.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-217-01：ommd agent-prompt <agent> <prompt> 顯示指定代理的回應
out=$(timeout 60 "$BIN" agent-prompt reviewer "檢查這段程式碼是否有漏洞" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -qi 'reviewer'; then
  ok 1 "agent-prompt reviewer 顯示代理回應（rc=0）"
else
  ng 1 "agent-prompt reviewer 未顯示代理回應（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-217-02：ommd agent-prompt nonexistent "test" 回錯誤訊息表明代理不存在
out=$(timeout 60 "$BIN" agent-prompt nonexistent "test" </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -qiE 'not exist|not found|找不到|不存在'; then
  ok 2 "agent-prompt nonexistent 回代理不存在錯誤（rc=$rc）"
else
  ng 2 "agent-prompt nonexistent 未回代理不存在錯誤（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-217-04：agent-prompt 支援代理名稱與標籤兩種指定方式（--label 與位置參數名稱）
out=$(timeout 60 "$BIN" agent-prompt --label reviewer --prompt "test" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 4 "agent-prompt --label reviewer 可執行（rc=0）"; else ng 4 "agent-prompt --label 異常（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

# AC-217-03：回應不加入 ommd memory 或主會話對話歷史（使用獨立 throwaway Agent；需檢查 memory/歷史，於驗收檔以原始碼證據說明）
skip 3 "agent-prompt 回應不加入 memory/主會話歷史（原始碼：commands/agent_prompt.rs 使用獨立 throwaway Agent，見驗收檔）"
# AC-217-05：cargo test --workspace 全綠（CI 判定；此處以本機原始碼編譯為佐證，非黑箱）
skip 5 "cargo test --workspace 全綠（CI 判定；不在本 CLI 黑箱腳本內）"

exit $fail
