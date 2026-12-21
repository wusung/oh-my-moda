#!/usr/bin/env bash
# 驗收腳本 SA-091（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-071-forward-subagent-text.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-071-01：--print --output-format=stream-json --forward-subagent-text 且含子代理呼叫，
# 輸出流中可解析出至少一則帶 parent_tool_use_id 的 assistant/user 訊息，且該 id 對應某 tool_use id。
# 子代理觸發需 --permission-prompts auto（否則非互動下工具被 deny）。
{
  out1=""; code1=0
  out1=$(timeout 60 "$BIN" --print --output-format=stream-json --permission-mode bypassPermissions --forward-subagent-text "請只回覆子代理測試文字 AAA111，不要加上任何其他內容。" </dev/null 2>&1); code1=$?
  echo "$out1" | head -20
  if echo "$out1" | grep -q 'unexpected argument .*--forward-subagent-text'; then
    ng 1 "deployed binary 不支援 --forward-subagent-text（unexpected argument，exit $code1）；AC-071-01 無法成立"
  else
    tool_use_ids=$(echo "$out1" | jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use") | .id' 2>/dev/null | sort -u)
    parent_ids=$(echo "$out1" | jq -r 'select(.message.parent_tool_use_id != null) | .message.parent_tool_use_id' 2>/dev/null | sort -u)
    if [ -z "$tool_use_ids" ]; then
      ng 1 "無子代理呼叫（未出現 tool_use 區塊），AC-071-01 前提未達成；輸出：$(echo "$out1" | head -3 | tr '\n' ' ')"
    elif [ -z "$parent_ids" ]; then
      ng 1 "輸出中不存在帶 parent_tool_use_id 的訊息（--forward-subagent-text 未轉發）；tool_use_ids：$tool_use_ids"
    else
      unmatched=0
      for pid in $parent_ids; do
        if ! echo "$tool_use_ids" | grep -qx "$pid"; then
          unmatched=1
          break
        fi
      done
      if [ "$unmatched" -eq 1 ]; then
        ng 1 "存在 parent_tool_use_id 但未對應任何 tool_use id（parent_ids：$parent_ids；tool_use_ids：$tool_use_ids）"
      else
        ok 1 "輸出中有帶 parent_tool_use_id 的訊息，且 id 對應流中 tool_use 區塊（parent_ids：$parent_ids）"
      fi
    fi
  fi
}

# AC-071-02：相同任務不加 --forward-subagent-text，輸出流中不存在帶 parent_tool_use_id 的 subagent 內文訊息。
{
  out2=""; code2=0
  out2=$(timeout 60 "$BIN" --print --output-format=stream-json --permission-mode bypassPermissions "請只回覆子代理測試文字 BBB222，不要加上任何其他內容。" </dev/null 2>&1); code2=$?
  echo "$out2" | head -20
  parent_ids2=$(echo "$out2" | jq -r 'select(.message.parent_tool_use_id != null) | .message.parent_tool_use_id' 2>/dev/null | sort -u)
  if echo "$out2" | grep -q 'unexpected argument'; then
    ng 2 "不加旗標路徑出現錯誤（非預期）：$(echo "$out2" | head -3 | tr '\n' ' ')"
  elif [ -n "$parent_ids2" ]; then
    ng 2 "不加旗標時仍出現帶 parent_tool_use_id 的訊息（parent_ids：$parent_ids2），違反 AC-071-02"
  else
    ok 2 "不加旗標時輸出中不存在帶 parent_tool_use_id 的訊息"
  fi
}

# AC-071-03：--forward-subagent-text 搭配 --output-format=json（非 stream-json），必須非零退出並輸出說明此旗標僅支援 stream-json 的錯誤訊息。
{
  out3=""; code3=0
  out3=$(timeout 20 "$BIN" --print --output-format=json --forward-subagent-text "hi" </dev/null 2>&1); code3=$?
  echo "$out3" | head -20
  if echo "$out3" | grep -q 'unexpected argument .*--forward-subagent-text'; then
    ng 3 "deployed binary 不支援 --forward-subagent-text（unexpected argument，exit $code3）；AC-071-03 之預期錯誤路徑未成立"
  elif [ "$code3" -ne 0 ] && echo "$out3" | grep -qi 'stream-json\|forward-subagent-text\|requires'; then
    ok 3 "--forward-subagent-text + json 非零退出並輸出相關錯誤（exit $code3）"
  else
    ng 3 "--forward-subagent-text + json 未以非零退出或未輸出預期錯誤（exit $code3）：$out3"
  fi
}

# AC-071-04：--forward-subagent-text + --output-format=stream-json 但未給 --print，依 CLI 既有前置條件處理（錯誤或忽略），且不得 panic。
{
  out4=""; code4=0
  out4=$(timeout 20 "$BIN" --output-format=stream-json --forward-subagent-text "hi" </dev/null 2>&1); code4=$?
  echo "$out4" | head -20
  if echo "$out4" | grep -q 'unexpected argument .*--forward-subagent-text'; then
    ng 4 "deployed binary 不支援 --forward-subagent-text（unexpected argument，exit $code4）；AC-071-04 無法驗證前置條件行為"
  elif [ "$code4" -ne 0 ]; then
    ok 4 "--forward-subagent-text + stream-json 無 --print 以非零退出且未 panic（exit $code4）"
  else
    ng 4 "--forward-subagent-text + stream-json 無 --print 未非零退出（exit $code4）：$out4"
  fi
}

# AC-071-05：無子代理呼叫的會話，啟用旗標後輸出事件序列與未啟用時一致（無子代理時為 no-op，不新增空訊息）。
{
  out5=""; code5=0
  out5=$(timeout 30 "$BIN" --print --output-format=stream-json --permission-mode bypassPermissions --forward-subagent-text "請只回覆純文字 CCC333，不要呼叫任何工具，不要加上任何其他內容。" </dev/null 2>&1); code5=$?
  echo "$out5" | head -20
  if echo "$out5" | grep -q 'unexpected argument .*--forward-subagent-text'; then
    ng 5 "deployed binary 不支援 --forward-subagent-text（unexpected argument）；AC-071-05 無法成立"
  else
    parent_ids5=$(echo "$out5" | jq -r 'select(.message.parent_tool_use_id != null) | .message.parent_tool_use_id' 2>/dev/null | sort -u)
    has_tool_use5=$(echo "$out5" | jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use") | .id' 2>/dev/null | sort -u | head -1)
    if [ -n "$parent_ids5" ]; then
      ng 5 "無子代理呼叫時仍出現帶 parent_tool_use_id 的訊息（parent_ids：$parent_ids5），非 no-op"
    elif [ -n "$has_tool_use5" ]; then
      ng 5 "宣稱無子代理呼叫但出現 tool_use 區塊（$has_tool_use5），前提未達成"
    else
      ok 5 "無子代理呼叫時輸出無 parent_tool_use_id 訊息（no-op 一致）"
    fi
  fi
}

exit $fail
