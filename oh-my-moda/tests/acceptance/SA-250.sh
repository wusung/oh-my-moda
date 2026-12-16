#!/usr/bin/env bash
# 驗收腳本 SA-250（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-239-subagent-system-prompt.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-239-01：建立子代理後，比較主代理與子代理處理相同標準任務時的回應語氣、長度與專業程度，應基本一致。
# ommd 子代理執行僅將提示詞排隊（forward），不呼叫模型；本環境模型端點 127.0.0.1:4000 回 HTTP 402，無模型回應可供比較。
skip 1 "AC-239-01 主/子代理回應一致性：子代理不叫模型（forward 僅排隊），且模型端點 402，無回應可比較，條件不可觸達"

# AC-239-02：透過除錯或內部機制擷取子代理 system prompt，必須能找到明確標示其為「子代理」的內容。
out=$(timeout 20 "$BIN" agent-prompt --json </dev/null 2>&1 | head -200)
if printf '%s\n' "$out" | grep -qi '子代理'; then
  ok 2 "子代理 system prompt 含「子代理」標示"
else
  ng 2 "子代理 system prompt 未見「子代理」標示（ommd agent-prompt --json 列出的各代理類型提示詞皆未標示子代理身份）"
  printf '%s\n' "$out" | head -20
fi

# AC-239-03：在主代理會話中設定特定記憶體內容後，建立子代理執行無關任務，子代理不應主動顯示或使用該記憶體內容。
# 需模型回應，且 ommd 子代理不消費使用者記憶；端點 402，條件不可觸達。
skip 3 "AC-239-03 記憶體隔離：需模型端點回應（402），且子代理執行不消費使用者記憶，條件不可觸達"

exit $fail
