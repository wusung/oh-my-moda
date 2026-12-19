#!/usr/bin/env bash
# 驗收腳本 SA-251（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-241-task-management.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：ommd -p --output-format stream-json 觀察 init.tools 與 tool_use（TodoWrite／todo 類工具）；
# 會話狀態以 ~/.moda/sessions/<id>.json 的 todos 欄位為輔助證據（唯讀）；互動 UI 以 script -qec 延遲送鍵。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
SID=$(cat /proc/sys/kernel/random/uuid)
SESS="$HOME/.moda/sessions/$SID.json"
TODO_RE='"name":"[^"]*([Tt]odo|TODO)[^"]*"'
# 只取 JSON 行（stdout 可能夾雜 note/warning）
jsonl() { grep '^{' ; }
todo_calls() { grep -E '"type":"tool_use"' | grep -E "$TODO_RE"; }
sess_todos() { [ -f "$SESS" ] && jq -c '.todos // empty' "$SESS" 2>/dev/null; }

# 前置（FR-241-01）：init 事件的工具清單是否含 TodoWrite／todo 工具
init=$(timeout 60 "$BIN" -p --output-format stream-json "ping" </dev/null 2>/dev/null | jsonl | grep '"subtype":"init"' | head -1)
tools=$(jq -c '.tools' <<<"$init" 2>/dev/null)
echo "INFO init.tools=$tools"
has_tool=0; grep -qiE '"[^"]*todo[^"]*"' <<<"$tools" && has_tool=1

# 1 AC-241-01：使用者說「我需要先建立一個檔案」→ todo 列表保留「建立一個檔案」項目
o1=$(timeout 90 "$BIN" -p --output-format stream-json --permission-prompts auto --session-id "$SID" \
  "我需要先建立一個檔案，之後再寫入內容。請先記下這些待辦步驟，現在不要建立檔案。" </dev/null 2>/dev/null | jsonl)
c1=$(todo_calls <<<"$o1"); t1=$(sess_todos)
echo "INFO #1 todo_tool_use=$(head -c 400 <<<"$c1") session.todos=$(head -c 400 <<<"$t1")"
if [ $has_tool = 1 ] && { grep -q '建立' <<<"$c1" || grep -q '建立' <<<"$t1"; }; then
  ok 1 "todo 列表含「建立一個檔案」項目"
else
  ng 1 "無 todo 工具呼叫／會話無 todos（tools 不含 todo 類工具=$((1-has_tool)))"
  jq -r 'select(.type=="result").result' <<<"$o1" 2>/dev/null | head -8
fi

# 2 AC-241-02：說「我已完成建立檔案」→ 該項目標記為完成
echo hello > notes.txt
o2=$(timeout 90 "$BIN" -p --output-format stream-json --permission-prompts auto --resume "$SID" \
  "我已完成建立檔案（notes.txt 已存在）。請更新待辦事項列表。" </dev/null 2>/dev/null | jsonl)
c2=$(todo_calls <<<"$o2"); t2=$(sess_todos)
echo "INFO #2 todo_tool_use=$(head -c 400 <<<"$c2") session.todos=$(head -c 400 <<<"$t2")"
if grep -qE '"status"[^,}]*"completed"' <<<"$c2$t2"; then
  ok 2 "建立檔案項目標為 completed"
else
  ng 2 "未見 todo 項目狀態更新為 completed"
  jq -r 'select(.type=="result").result' <<<"$o2" 2>/dev/null | head -8
fi

# 3 AC-241-03：完成一個步驟後，ommd 在合適時機建議標記完成（或主動更新 todo 為完成）
o3=$(timeout 90 "$BIN" -p --output-format stream-json --permission-prompts auto --resume "$SID" \
  "請把 hello world 寫入 notes.txt。" </dev/null 2>/dev/null | jsonl)
c3=$(todo_calls <<<"$o3"); r3=$(jq -r 'select(.type=="result").result' <<<"$o3" 2>/dev/null)
echo "INFO #3 todo_tool_use=$(head -c 400 <<<"$c3")"
if grep -qE '"status"[^,}]*"completed"' <<<"$c3" || grep -qiE '(標記|標為|mark).{0,20}(完成|complete|done)' <<<"$r3"; then
  ok 3 "完成步驟後主動建議／更新 todo 為完成"
else
  ng 3 "完成步驟後未建議標記完成、亦無 todo 更新"
  head -8 <<<"$r3"
fi

# 補充（OQ-2，不計分）：互動 UI 是否有 /todos 查看指令
ui=$( (sleep 6; printf '/todos\r'; sleep 5; printf '/exit\r'; sleep 2) | script -qec "timeout 20 $BIN" /dev/null 2>&1 | head -c 20000 \
  | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r')
echo "INFO 互動 /todos：$(grep -m1 -E 'Unknown command|[Tt]odo' <<<"$(grep -v '^> /todos' <<<"$ui")")"

rm -f notes.txt
exit $fail
