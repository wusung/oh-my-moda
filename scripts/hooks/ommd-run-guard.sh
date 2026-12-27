#!/bin/bash
# PreToolUse(Bash) hook：執行 ommd/omd 必須有 timeout 且限制輸出量，且不得在背景執行。只在 moda 工作階段生效。
# 起因：2026-12-04 20:09 swe-1030 執行 `printf ... | ommd --interactive`（無 timeout），ommd 讀到 EOF 後
#       無限重印提示選單，自動轉背景後輸出檔 5.4G 寫滿 borealis 的 tmpfs /tmp（issue-herdr T-048 回報 OOM）。
# 規則（skill reference/guards.md）：
#   - 每個 ommd/omd 呼叫各自要被 timeout 直接包住：同一個簡單指令中 `timeout [選項] <時長> [env／nice…] ommd …`；
#     時長 >0 且 ≤600 秒，-s 只能 TERM／KILL／INT／HUP，不得 --foreground
#   - 輸出上限逐條管線：ommd 所在管線要接到 head／tail（或 grep -m N、wc），ommd 那一段的 stdout／stderr 不得導向檔案（/dev/null 除外）；
#     ( )、{ } 群組內的 ommd 看群組之後的管線；$( ) 內的 ommd 要在 $( ) 裡面就限制
#   - 不得背景或分離執行：run_in_background、shell `&`、nohup／setsid／coproc／systemd-run 包住，
#     或指令中有 ommd 字樣且用 disown／tmux／screen／at／batch／script／daemonize
# 判斷方式：lib-hook.sh 的 hook_lex 依 shell 詞法切記號（引號拆字、$'…'、續行、註解、heredoc 本文都先處理；雙引號內的 $( ) 仍檢查），
#   指令名支援 brace／glob 展開比對（{ommd,}、omm?、omm[d]）。
set -u
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "ommd-run-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
hook_is_agent_session || exit 0   # 先判斷工作階段：非 moda／ommd-moda 直接放行（不讀 stdin、不跑 fail-closed 外殼；2026-12-09 審查 Q2）
hook_failclosed ommd-run "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
in=$(cat)
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "ommd-run-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
[ "$(jq -r '.tool_name // empty' <<<"$in")" = Bash ] || exit 0
c=$(jq -r '.tool_input.command // empty' <<<"$in")
bg=$(jq -r '.tool_input.run_in_background // false' <<<"$in")
# 快速放行：原字串沒有 m、\、glob 字元就不可能拼出或展開成 ommd/omd（$'\x6d' 這類跳脫含 \，一律詳查）
[[ $c == *[mM\\*?[]* || $c == *kill* ]] || exit 0
deny() { hook_deny ommd-run "" "$c" "已攔截：$1 規定：執行 ommd/omd 一律 \`timeout 60 <ommd 指令> </dev/null 2>&1 | head -200\`（互動模式用 printf 餵輸入時同樣要 timeout＋head；每個 ommd 呼叫各自緊接 timeout），只在沙盒、前景執行，不得 run_in_background、\`&\`、nohup／setsid。原因：ommd 互動模式讀到 EOF 不結束會無限輸出（缺陷 D-002），2026-12-04 曾寫出 5.4G 檔案造成主機 OOM。"
}
# is_ommd <字>：basename 是 ommd/omd，或 brace／glob 展開後可能是（只對安全字元集合做 brace 展開，不執行任何東西）
is_ommd() {
  local w=${1##*/} x; local -a ex=("$w")
  [[ $w == *[mM*?[]* ]] || return 1
  if [[ $w == *'{'*'}'* && $w =~ ^[A-Za-z0-9_.{},?*-]+$ && $w != *..* ]]; then set -f; eval "ex=($w)"; set +f; fi
  for x in "${ex[@]}"; do x=${x##*/}; [ -n "$x" ] || continue
    # shellcheck disable=SC2053   # 右側不加引號：把字當 glob 樣式比對
    [[ ommd == $x || omd == $x ]] && return 0; done
  return 1
}
# pkill／killall 的樣式比對得到下列常駐行程或別人的 cargo test 就擋（起因 2026-12-27：qa 執行 pkill -f "ommd"，10 次停掉工作中的 ommd、狀態回報與回歸）
LIVE=$'/home/u/.cargo/bin/ommd --model\nommd\nbash /w/oh-my-moda/scripts/ommd-agent-report.sh\npython3 -I /w/oh-my-moda/scripts/py/regress_home_guard.py run\nclaude\ncargo test --workspace --no-fail-fast'
hook_lex "$c"
BG=' nohup setsid coproc systemd-run '
found=0; mention=0; detach=0
[[ $HFULL =~ (^|[^[:alnum:]_-])(ommd|omd)([^[:alnum:]_-]|$) ]] && mention=1
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"
  [ "$HCF" = 1 ] || continue   # 沒有可能拼成 ommd 的字、也沒有分離執行指令
  [ ${#HW[@]} -gt 0 ] || continue
  hook_head
  cmd=${HW[HH]:-}
  case ${cmd##*/} in disown|tmux|screen|at|batch|script|daemonize|nohup|setsid|systemd-run) detach=1 ;; esac
  for b in $HCHAIN; do [[ $BG == *" $b "* ]] && detach=1; done
  if [[ ${cmd##*/} =~ ^(pkill|killall)$ && " ${HW[*]} " != *" -P"* ]]; then
    pat=""
    for w in "${HW[@]:HH+1}"; do
      [[ $w == -* ]] && continue
      pat=$w
      break
    done
    [ -n "$pat" ] && grep -qE -- "$pat" <<<"$LIVE" 2>/dev/null && hook_deny ommd-run "" "$c" "已攔截：\`${cmd##*/} $pat\` 的樣式太寬，會停掉其他分頁正在用的 ommd、claude、回歸或 cargo test。只停自己啟動的程式：啟動時記下 PID（\`P=\$!\`）再 \`kill \"\$P\"\`，或用含自己沙盒完整路徑的樣式。"
  fi
  is_ommd "$cmd" || continue
  found=1
  seg="${HW[*]}"; seg=${seg:0:80}
  [ "$HTO" = 1 ] || deny "ommd/omd 呼叫沒有被 timeout 直接包住（\`$seg\`；timeout 要包在同一個簡單指令中的 ommd 前面，套在別的指令上無效）。"
  [ -z "$HTOBAD" ] || deny "timeout 不合規：$HTOBAD（\`$seg\`）。"
  for b in $HCHAIN; do [[ $BG == *" $b "* ]] && deny "ommd/omd 不得在背景或分離執行（$b）。"; done
  # ommd 那一段的 stdout／stderr 不得導向檔案（/dev/null 除外）；stdout、stderr 都丟 /dev/null 時不需要輸出上限
  onull=0; enull=0
  for ((i = 0; i + 1 < ${#HR[@]} || i < ${#HR[@]}; i += 2)); do
    op=${HR[i]}; tg=${HR[i+1]:-}
    case $op:$tg in '>:/dev/null'|'1>:/dev/null'|'>>:/dev/null') onull=1 ;; '2>:/dev/null'|'2>>:/dev/null') enull=1 ;; '&>:/dev/null'|'&>>:/dev/null') onull=1; enull=1 ;; '2>&1':*) enull=$onull ;; esac
    case $op in *[\<\>]'&'[0-9]*|*'>&-'|'<'*|[0-9]'<'*|*'<<'*) continue ;; esac
    [[ $op == *'>'* ]] && [ "$tg" != /dev/null ] && deny "ommd/omd 的輸出不得導向檔案（$op $tg）；一律接 | head／| tail。"
  done
  [ "$onull$enull" = 11 ] || [ "$HLIM" = 1 ] || deny "缺少輸出上限：ommd 所在管線要接到 | head／| tail（\`$seg\`）。"
done
[ "$found" = 1 ] || [ "$mention" = 1 ] || exit 0
[ "$detach" = 1 ] && deny "指令含 ommd/omd 且使用 disown／tmux／screen／at／batch／script 等分離執行。"
[ "$found" = 1 ] || exit 0
[ "$bg" = true ] && deny "ommd/omd 不得在背景執行（run_in_background）。"
[ "$HAMP" = 1 ] && deny "ommd/omd 不得在背景執行（shell \`&\`）。"
exit 0
