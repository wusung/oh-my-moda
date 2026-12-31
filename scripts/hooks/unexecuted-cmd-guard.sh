#!/bin/bash
# Stop hook：攔截「回覆裡列出指令、卻沒用 Bash tool 執行」（Mistral 常見：把寫出指令當成已執行）。
# 用法：
#   Stop hook  ：stdin 為 hook JSON；只在 moda 工作階段（ANTHROPIC_BASE_URL=127.0.0.1:4000）生效。
#   稽核模式  ：unexecuted-cmd-guard.sh --audit <transcript.jsonl>...  逐輪列出未執行指令。
set -u
[ "${1:-}" = --audit ] && HOOK_LIB_FULL=1   # 稽核模式在任何工作階段都完整載入 lib
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "unexecuted-cmd-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），本輪未檢查（Stop hook fail-open 但可見）；請回報 coordinator 修 hook" >&2; exit 1; }   # 固定 PATH／jq（2026-12-08 審查 H4）
[ "${1:-}" = --audit ] || hook_is_agent_session || exit 0   # 先判斷工作階段：非 moda／ommd-moda 直接放行（不讀 stdin、不跑 fail-closed 外殼；2026-12-09 審查 Q2）
JQ_TURNS='
  # 輸入以 -R -s 讀整份 transcript：逐行 fromjson?，略過寫到一半或損壞的行（輸入問題不算 hook 失敗；編譯錯誤仍會報錯）
  [ split("\n")[] | fromjson? | objects ] |
  # Normalize ommd 每行一個 JSON 會話檔為 Claude Code 形狀，供後續統一處理：
  #   ommd user   {"type":"user","text":"…"}            → Claude Code user
  #   ommd assistant {"type":"assistant","text":"…","tool_calls":[{"arguments":{"command":"…"}}]}
  #                                            → Claude Code assistant
  #   ommd tool_result / request_usage → 非 user/assistant，被後續 select 濾除
  map(
    if .type=="user" and has("text") then
      {type:"user", message:{role:"user", content:[{type:"text", text:.text}]}}
    elif .type=="assistant" and (has("text") or has("tool_calls")) then
      {type:"assistant", message:{role:"assistant", content:
        (([.tool_calls[]? | select(has("arguments")) | {type:"tool_use", id:(.tool_call_id//""), name:"Bash", input:{command:(.arguments.command//"")}}]
         + ([.text?] | map(select(type=="string" and length>0) | {type:"text", text:.}))))
      }}
    else . end
  ) |
  [ .[] | select(.type=="user" or .type=="assistant") ] |
  reduce .[] as $e ([];
    if $e.type=="user" and ($e.isMeta|not) and
       (($e.message.content|type)=="string" or ([$e.message.content[]?|select(.type=="text")]|length>0))
    then . + [{cmds:[], tail:""}]
    elif $e.type=="assistant" and length>0 then
      reduce ($e.message.content[]?) as $b (.;
        if $b.type=="tool_use" then .[-1].cmds += [($b.input.command // "" | tostring)] | .[-1].tail = ""
        elif $b.type=="text" then .[-1].tail += "\n" + $b.text else . end)
    else . end)
  # 注意：物件值含二元 + 時整段加括號——jq 1.7 不接受 {k: a + b}（1.8 才接受；CI 固定 jq 1.7.1，2026-12-08 run 48044741819 因此靜默失效）
  # Stop hook 觸發時 transcript 可能尚未寫入最後一段文字：以 hook 輸入的 last_assistant_message 補上。
  | (if length>0 and $lam != "" and (.[-1].tail | contains($lam) | not) then .[-1].tail += "\n" + $lam else . end)
  | map(. as $t | {missing: ( [ $t.tail | split("\n")[]
      | select(test("未執行") | not)
      | (capture("(?<c>(herdr (agent (prompt|send-keys)|tab (create|close)|pane run)|git (-C \\S+ )?(commit|merge|worktree (add|remove)|branch -[dD]|tag|rebase|push)|cargo install)\\b.*)").c // empty)
      | gsub("[`│|]+.*$"; "")
      | . as $l | ($l | split(" ") | map(select(length>0)) | .[0:4] | join(" ")) as $k
      | select(($t.cmds | map(gsub("\\s+";" ") | contains($k)) | any) | not) ]
    + (if ($t.tail | test("已(送|發送|轉送|送測|通知|派|指派|交給|轉交)|收到通知|Prompt sent")) and
          (($t.cmds | map(contains("herdr agent prompt")) | any) | not)
       then ["(回覆聲稱已送出/通知/指派，但本輪沒有執行任何 herdr agent prompt)"] else [] end)
    + (if ($t.tail | test("<(bash|read|write|edit|command|file_path)>|(?m)^\\s*(Tool|工具)\\s*[:：]\\s*(Bash|Read|Edit|Write)\\b"))
       then ["(回覆含 <bash>/<read> 等文字標籤：那是純文字，不是 tool 呼叫，什麼都沒執行)"] else [] end) )})'

LOG=/home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
if [ "${1:-}" = --audit ]; then
  shift; rc=0
  for f in "$@"; do
    jq -R -s -r --arg lam "" --arg f "$(basename "$f")" "$JQ_TURNS"' | to_entries[] | select(.value.missing|length>0)
      | "\($f) turn#\(.key): \(.value.missing|join(" ║ "))"' "$f" || { echo "unexecuted-cmd-guard --audit：jq 處理 $f 失敗（見上方錯誤）" >&2; rc=1; }
  done
  exit $rc
fi

# jq 編譯／執行失敗不得靜默放行（2026-12-08：jq 1.7 編譯 JQ_TURNS 失敗被 2>/dev/null || exit 0 吞掉，防護無聲失效）。
# 定位：Stop hook 是提醒性防護，失敗時 fail-open 但可見——stderr 印錯誤、寫擋下紀錄（HOOKERR）、exit 1（非阻擋錯誤，介面會顯示 Stop hook error）。
# 不 fail-closed：每輪結束都被擋會讓 agent 陷入無法自行修復的重試。
jqerr() {
  echo "unexecuted-cmd-guard：jq 失敗（$1），本輪未檢查未執行指令。請回報 coordinator 修 hook。jq：$(head -c 300 <<<"$2")" >&2
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} HOOKERR unexecuted-cmd-guard jq $1 | $(head -c 200 <<<"$2" | tr '\n' ' ')" 2>/dev/null >> $LOG
  exit 1
}
in=$(cat)
sha=$(jq -r '.stop_hook_active // false' <<<"$in" 2>&1) || jqerr "讀取 hook 輸入" "$sha"
[ "$sha" = true ] && exit 0
tp=$(jq -r '.transcript_path // empty' <<<"$in" 2>&1) || jqerr "讀取 hook 輸入" "$tp"
[ -f "$tp" ] || exit 0
lam=$(jq -r '.last_assistant_message // empty' <<<"$in" 2>&1) || jqerr "讀取 hook 輸入" "$lam"
errf=$(mktemp) || jqerr "mktemp" "無法建立暫存檔"
# 只解析尾端（2026-12-09 效能：jq -R -s 讀整份長 transcript 曾吃 168 MB、單核 50%，主機 swap 已滿）。
# Stop 只判斷最後一輪：從尾端 2 MB 開始解析（截斷後丟掉第一行不完整的 JSON），尾端內沒有任何「真正的 user 輸入」（最後一輪的起點在更前面）
# 就把範圍乘 4 重試，上限 32 MB；到上限仍找不到起點 → 以上限內的內容判斷（該輪本身超過 32 MB，視為放行）。檔案比範圍小就整份解析（行為同舊版）。
# OMMD_UCG_CHUNK／OMMD_UCG_MAX（位元組）只給 hooks-test 覆寫。--audit 維持全檔解析。
sz=$(stat -c %s -- "$tp" 2>/dev/null || echo 0)
c=${OMMD_UCG_CHUNK:-2097152}; cap=${OMMD_UCG_MAX:-33554432}
while :; do
  if [ "$sz" -le "$c" ]; then whole=1; else whole=0; fi
  res=$( { if [ "$whole" = 1 ]; then cat -- "$tp"; else tail -c "$c" -- "$tp" | tail -n +2; fi; } \
         | jq -R -s -c --arg lam "$lam" "$JQ_TURNS"' | {n: length, m: (.[-1].missing // [])}' 2>"$errf"); r=$?
  [ $r -eq 0 ] || break
  n=$(jq -r '.n' <<<"$res" 2>>"$errf") || { r=1; break; }
  { [ "$n" -gt 0 ] || [ "$whole" = 1 ] || [ "$c" -ge "$cap" ]; } && break
  c=$((c * 4)); [ "$c" -gt "$cap" ] && c=$cap
done
[ $r -eq 0 ] && { miss=$(jq -r '.m[]' <<<"$res" 2>>"$errf") || r=1; }
err=$(cat "$errf"); rm -f "$errf"
[ $r -eq 0 ] || jqerr "分析 transcript（exit $r）" "$err"
[ -n "$miss" ] || exit 0
echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} $(tr '\n' '|' <<<"$miss")" >> $LOG
out=$(jq -n --arg m "$miss" '{decision:"block", reason:("你的回覆列出了下列指令，但本輪沒有用 Bash tool 執行過：\n" + $m + "\n寫出指令不等於執行。請現在逐一用 Bash tool 實際執行，並在回覆中貼上真實輸出；若決定不執行，明確說明「未執行」及原因。不要 prompt 自己。")}' 2>&1) || jqerr "產生阻擋 JSON" "$out"
printf '%s\n' "$out"
