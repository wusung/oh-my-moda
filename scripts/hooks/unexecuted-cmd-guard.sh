#!/usr/bin/env bash
# Stop hook：攔截「回覆裡列出指令、卻沒用 Bash tool 執行」（Mistral 常見：把寫出指令當成已執行）。
# 用法：
#   Stop hook  ：stdin 為 hook JSON；只在 moda 工作階段（ANTHROPIC_BASE_URL=127.0.0.1:4000）生效。
#   稽核模式  ：unexecuted-cmd-guard.sh --audit <transcript.jsonl>...  逐輪列出未執行指令。
set -u
JQ_TURNS='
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
  # Stop hook 觸發時 transcript 可能尚未寫入最後一段文字：以 hook 輸入的 last_assistant_message 補上。
  | (if length>0 and $lam != "" and (.[-1].tail | contains($lam) | not) then .[-1].tail += "\n" + $lam else . end)
  | map(. as $t | {missing: [ $t.tail | split("\n")[]
      | select(test("未執行") | not)
      | (capture("(?<c>(herdr (agent (prompt|send-keys)|tab (create|close)|pane run)|git (-C \\S+ )?(commit|merge|worktree (add|remove)|branch -[dD]|tag|rebase|push)|cargo install)\\b.*)").c // empty)
      | gsub("[`│|]+.*$"; "")
      | . as $l | ($l | split(" ") | map(select(length>0)) | .[0:4] | join(" ")) as $k
      | select(($t.cmds | map(gsub("\\s+";" ") | contains($k)) | any) | not) ]
    + (if ($t.tail | test("已(送|發送|轉送|送測|通知|派|指派|交給|轉交)|收到通知|Prompt sent")) and
          (($t.cmds | map(contains("herdr agent prompt")) | any) | not)
       then ["(回覆聲稱已送出/通知/指派，但本輪沒有執行任何 herdr agent prompt)"] else [] end)
    + (if ($t.tail | test("<(bash|read|write|edit|command|file_path)>|(?m)^\\s*(Tool|工具)\\s*[:：]\\s*(Bash|Read|Edit|Write)\\b"))
       then ["(回覆含 <bash>/<read> 等文字標籤：那是純文字，不是 tool 呼叫，什麼都沒執行)"] else [] end) })'

if [ "${1:-}" = --audit ]; then
  shift
  for f in "$@"; do
    jq -s -r --arg lam "" --arg f "$(basename "$f")" "$JQ_TURNS"' | to_entries[] | select(.value.missing|length>0)
      | "\($f) turn#\(.key): \(.value.missing|join(" ║ "))"' "$f" 2>/dev/null
  done
  exit 0
fi

in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || [ "${OMMD_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0   # moda 與 ommd-moda（swe-ommd）都受防護（2026-12-07 安全審查）
[ "$(jq -r '.stop_hook_active // false' <<<"$in")" = true ] && exit 0
tp=$(jq -r '.transcript_path // empty' <<<"$in"); [ -f "$tp" ] || exit 0
lam=$(jq -r '.last_assistant_message // empty' <<<"$in")
miss=$(jq -s -r --arg lam "$lam" "$JQ_TURNS"' | (.[-1].missing // []) | .[]' "$tp" 2>/dev/null) || exit 0
[ -n "$miss" ] || exit 0
echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} $(tr '\n' '|' <<<"$miss")" >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
jq -n --arg m "$miss" '{decision:"block", reason:("你的回覆列出了下列指令，但本輪沒有用 Bash tool 執行過：\n" + $m + "\n寫出指令不等於執行。請現在逐一用 Bash tool 實際執行，並在回覆中貼上真實輸出；若決定不執行，明確說明「未執行」及原因。不要 prompt 自己。")}'
