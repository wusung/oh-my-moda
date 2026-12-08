#!/usr/bin/env bash
# PreToolUse(Bash) hook：執行 ommd/omd 必須有 timeout 且限制輸出量，且不得在背景執行。只在 moda 工作階段生效。
# 起因：2026-12-04 20:09 swe-1030 執行 `printf ... | ommd --interactive`（無 timeout），ommd 讀到 EOF 後
#       無限重印提示選單，自動轉背景後輸出檔 5.4G 寫滿 borealis 的 tmpfs /tmp（issue-herdr T-048 回報 OOM）。
# 規則（skill reference/guards.md）：
#   - 每個 ommd/omd 呼叫各自要被 timeout 直接包住：同一個簡單指令中 `timeout [選項] <時長> [env／nice…] ommd …`，
#     時長 >0 且 ≤600s；複合指令（; && || | & 換行、( )、$( )、` `、{ }）逐段判斷（2026-12-08：`timeout 5 true; ommd …` 不再放行）
#   - 不得背景執行：run_in_background、shell `&`、nohup／setsid／disown／coproc／daemonize／systemd-run（2026-12-08）
#   - 指令中要有輸出上限（| head／| tail／| grep -m N／| wc）
# 判斷方式：單字引號（'ommd'、om""md）與反斜線跳脫先還原成字面，其餘引號內容去掉（rg 樣式、herdr pane run 的字串不算執行）。
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || [ "${OMMD_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0   # moda 與 ommd-moda（swe-ommd）都受防護（2026-12-07 安全審查）
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "ommd-run-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
[ "$(jq -r '.tool_name // empty' <<<"$in")" = Bash ] || exit 0
c=$(jq -r '.tool_input.command // empty' <<<"$in")
bg=$(jq -r '.tool_input.run_in_background // false' <<<"$in")
n=$(sed -zE "s/\\\\([A-Za-z0-9_./-])/\1/g; s/'([A-Za-z0-9_./=-]*)'/\1/g; s/\"([A-Za-z0-9_./=-]*)\"/\1/g; s/'[^']*'/''/g; s/\"[^\"]*\"/\"\"/g" <<<"$c")
grep -qE '(^|[^[:alnum:]_.-])(ommd|omd)([^[:alnum:]_-]|$)' <<<"$n" || exit 0
deny() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY ommd-run | ${c:0:200}" 2>/dev/null >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "已攔截：$1 規定：執行 ommd/omd 一律 \`timeout 30 <ommd 指令> </dev/null 2>&1 | head -100\`（互動模式用 printf 餵輸入時同樣要 timeout＋head；每個 ommd 呼叫各自緊接 timeout），只在沙盒、前景執行，不得 run_in_background、\`&\`、nohup／setsid。原因：ommd 互動模式讀到 EOF 不結束會無限輸出（缺陷 D-002），2026-12-04 曾寫出 5.4G 檔案造成主機 OOM。" \
    '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}
is_ommd() { [[ ${1##*/} =~ ^(ommd|omd)$ ]]; }
dur_ok() { # timeout 時長：>0 且 ≤600 秒（Bash tool 上限 10 分鐘；0 等於不限時）
  [[ $1 =~ ^([0-9]+(\.[0-9]+)?|\.[0-9]+)([smhd]?)$ ]] || return 1
  awk -v v="${BASH_REMATCH[1]}" -v u="${BASH_REMATCH[3]}" 'BEGIN{m=(u=="m")?60:(u=="h")?3600:(u=="d")?86400:1; s=v*m; exit !(s>0 && s<=600)}'
}
WRAP='^(env|command|exec|nice|ionice|stdbuf|nohup|setsid|chrt|taskset|xargs|watch|sudo|doas|time|unbuffer|flock|parallel|systemd-run)$'
# classify <字…>：一個簡單指令 → none（沒執行 ommd）｜untimed｜timed｜baddur（timeout 時長不合法）
classify() {
  local t r d
  while [ $# -gt 0 ]; do   # 前置的變數設定、保留字、重導向
    t=$1
    if [[ $t =~ ^[A-Za-z_][A-Za-z0-9_]*\+?= ]] || [[ $t =~ ^(!|if|then|do|else|elif|while|until)$ ]]; then shift; continue; fi
    if [[ $t =~ ^[0-9]*(\<|\>|\>\>|\<\<|\<\<\<|\<\>)$ ]]; then shift; [ $# -gt 0 ] && shift; continue; fi
    if [[ $t =~ ^[0-9]*[\<\>] ]]; then shift; continue; fi
    break
  done
  [ $# -gt 0 ] || { echo none; return; }
  t=${1##*/}; shift
  if is_ommd "$t"; then echo untimed; return; fi
  if [ "$t" = timeout ]; then
    while [ $# -gt 0 ]; do case $1 in -s|-k|--signal|--kill-after) shift; [ $# -gt 0 ] && shift ;; -*) shift ;; *) break ;; esac; done
    d=${1:-}; [ $# -gt 0 ] && shift
    r=$(classify "$@")
    if [ "$r" = none ]; then echo none; elif dur_ok "$d"; then echo timed; else echo baddur; fi
    return
  fi
  if [[ $t =~ $WRAP ]]; then
    [ "$t" = command ] && [[ ${1:-} =~ ^-[vV]$ ]] && { echo none; return; }   # command -v ommd 是查詢
    while [ $# -gt 0 ]; do   # 包裝指令：找到第一個 timeout 或 ommd，從那裡判斷（env -u X ommd、xargs -I{} ommd、sudo -u u ommd）
      if [ "${1##*/}" = timeout ] || is_ommd "$1"; then classify "$@"; return; fi
      shift
    done
  fi
  echo none
}
# 背景執行：去掉 && 與重導向的 &（2>&1、>&2、&>、|&）後仍有 & → 背景
amp=$(sed -zE 's/&&//g; s/[0-9]*[<>]&[0-9-]*//g; s/&>>?//g; s/\|&/|/g' <<<"$n")
# 逐段：; && || | & 換行 ( ) $( ` { }
found=0
while IFS= read -r seg; do
  read -ra w <<<"$seg"
  [ ${#w[@]} -gt 0 ] || continue
  case $(classify "${w[@]}") in
    untimed) deny "ommd/omd 呼叫沒有被 timeout 直接包住（\`$(sed -E 's/^\s+//' <<<"$seg" | head -c 80)\`；timeout 要包在同一個簡單指令中的 ommd 前面，套在別的指令上無效）。" ;;
    baddur)  deny "timeout 時長須 >0 且 ≤600 秒（\`$(sed -E 's/^\s+//' <<<"$seg" | head -c 80)\`）。" ;;
    timed)   found=1 ;;
  esac
done < <(sed -E 's/\|&/|/g; s/[0-9]*[<>]&[0-9-]*/ /g; s/&>>?/>/g; s/\$\(|&&|\|\||[;&|()`{}]/\n/g' <<<"$n")
[ "$found" = 1 ] || exit 0
[ "$bg" = true ] && deny "ommd/omd 不得在背景執行（run_in_background）。"
[[ $amp == *'&'* ]] && deny "ommd/omd 不得在背景執行（shell \`&\`）。"
grep -qE '(^|[^[:alnum:]_-])(nohup|setsid|disown|coproc|daemonize|systemd-run)([^[:alnum:]_-]|$)' <<<"$n" && deny "ommd/omd 不得在背景執行（nohup／setsid／disown／coproc）。"
grep -qE '\|&?\s*(head|tail)\b|\|&?\s*grep\s+(-\S+\s+)*-m\s*[0-9]|\|&?\s*wc\b' <<<"$c" || deny "缺少輸出上限（| head／| tail／| grep -m N）。"
exit 0
