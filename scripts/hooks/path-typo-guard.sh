#!/bin/bash
# PreToolUse(Write|Edit|Bash) hook：禁止寫入拼錯的目錄（oh-my-odda 等）。只在 moda 工作階段生效。
# 讀取、diff、git rm、git mv（移出錯誤目錄）放行，供整併使用。
# 另擋：非 review 角色以 shell 寫入 review 判定單 handoff/PR-<n>-review.md。
set -u
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "path-typo-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }   # 固定 PATH／jq（2026-12-08 審查 H4）
hook_failclosed path-typo "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || [ "${OMMD_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0   # moda 與 ommd-moda（swe-ommd）都受防護（2026-12-07 安全審查）
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "path-typo-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
BAD='oh-my-odda|oh-my-mdoa|oh-my-omoda|oh-my-omda'
tool=$(jq -r '.tool_name // empty' <<<"$in")
deny() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY typo-path | ${1:0:200}" >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "已攔截：路徑含拼錯的目錄名（$(grep -oE "$BAD" <<<"$1" | head -1)）。專案根目錄是 /home/ubuntu/Workspace/oh-my-moda，Rust workspace 是其下的 oh-my-moda/；REQ 文件唯一位置 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/。請改用正確路徑。" \
    '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}
# 放錯層的目錄（2026-12-05：cwd 在 Rust workspace oh-my-moda/ 時用相對路徑寫 handoff/、docs/coordination/，
# 產生 oh-my-moda/handoff/、oh-my-moda/docs/coordination/；正確位置在專案根目錄）
R=/home/ubuntu/Workspace/oh-my-moda
cwd=$(jq -r '.cwd // empty' <<<"$in")
deny_inner() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY inner-dir | ${1:0:200}" >> $R/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "已攔截：放錯層的路徑。交接單寫 $R/handoff/、coordination 紀錄寫 $R/docs/coordination/、backlog 與 REQ 寫 $R/oh-my-moda/docs/requirements/、CLI 程式碼在 $R/oh-my-moda/crates/oh-my-moda-cli/src/main.rs（$R/oh-my-moda/main.rs 不會被編譯）。一律用絕對路徑。" \
    '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}
# 2026-12-07 起另擋：根目錄 docs/requirements/（backlog／REQ 正本在 oh-my-moda/docs/requirements/；c54647d 寫錯層把正本清空）、
# 殘留檔 oh-my-moda/main.rs（不屬任何 crate、不會被編譯；SA-016/061/204/011/062 把實作寫在這裡）
inner() { local x=$1; [[ "$x" == /* ]] || x="$cwd/$x"; [[ "$x" == "$R/oh-my-moda/handoff/"* || "$x" == "$R/oh-my-moda/docs/coordination/"* || "$x" == "$R/docs/requirements/"* || "$x" == "$R/oh-my-moda/main.rs" ]]; }
case "$tool" in
  Write|Edit|MultiEdit|NotebookEdit)
    p=$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' <<<"$in")
    inner "$p" && deny_inner "$p"
    grep -qE "$BAD" <<<"$p" && deny "$p" ;;
  Bash)
    c=$(jq -r '.tool_input.command // empty' <<<"$in")
    # 重導向／tee 寫到放錯層的目錄
    while read -r t; do [ -n "$t" ] && inner "$t" && deny_inner "$c"; done < <(grep -oP '(>>?|\btee(\s+-a)?)\s*\K[^\s;&|]+' <<<"$c" | tr -d "\"'")
    # backlog.md 只能用 Edit（2026-12-07：PM 以 sed 改 backlog，兩次把整張表的 | 刪光、刪掉 SA-210 列，另一次把 env 輸出附加進去）
    if grep -q 'backlog\.md' <<<"$c" && ! grep -qE '^\s*git( -C \S+)? (restore|show|diff|log|add|commit)\b' <<<"$c" \
       && grep -qE "\b(sed|perl)\b[^;&|]*\s-i|>>?\s*[\"']?\S*backlog\.md|\btee\b[^;&|]*backlog\.md|\b(cp|mv|install|truncate)\b[^;&|]*backlog\.md|open\([^)]*backlog\.md|write_text" <<<"$c"; then
      echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY backlog-shell | ${c:0:200}" >> $R/docs/coordination/unexecuted-cmd.log
      jq -n --arg r "已攔截：backlog.md 只能用 Edit tool 修改（先 Read，old_string 從 Read 輸出逐字複製，一次改一列）。不得用 sed／awk／重導向／tee／python 改寫——2026-12-07 這樣做兩次把整張表的 | 刪光並刪掉 SA-210 列。改壞了：git -C $R restore --source=HEAD -- oh-my-moda/docs/requirements/backlog.md 後重做。" \
        '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'; exit 0
    fi
    # 出版計畫 next.md 只能用 scripts/release-plan.sh 改；出版狀態目錄只由腳本寫
    if grep -qE 'docs/releases/next\.md|\.local/state/oh-my-moda/release/' <<<"$c" && ! grep -qE '^\s*git( -C \S+)? (show|diff|log|add|commit)\b' <<<"$c" \
       && grep -qE "(>>?|\btee\b[^;&|]*|\b(sed|perl)\b[^;&|]*\s-i[^;&|]*|\b(cp|mv|install|truncate|touch|ln|rm|dd|rsync)\b[^;&|]*)\s*[\"']?\S*(docs/releases/next\.md|\.local/state/oh-my-moda/release/)|open\([^)]*(next\.md|oh-my-moda/release/)|write_text" <<<"$c"; then
      echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY release-plan-shell | ${c:0:200}" >> $R/docs/coordination/unexecuted-cmd.log
      jq -n --arg r "已攔截：出版計畫 docs/releases/next.md 只能由 PM 以 bash $R/scripts/release-plan.sh 修改（會驗證並 commit；release.sh 只讀 main 上的版本）；~/.local/state/oh-my-moda/release/（hold、manifest、切點紀錄 cut/、backport 登記）只由 release.sh／backport-register.sh 寫入。" \
        '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'; exit 0
    fi
    # review 單 handoff/PR-<n>-review.md 只由 review tab 寫（review tab 沒有 Bash；其他角色以 shell 寫入等於偽造判定）
    if [ "${OMMD_AGENT_ROLE:-}" != review ] && grep -qE 'PR-[0-9]+-review\.md' <<<"$c" \
       && grep -qE ">>?\s*[\"']?\S*PR-[0-9]+-review\.md|\btee\b[^;&|]*PR-[0-9]+-review\.md|\b(sed|perl)\b[^;&|]*\s-i[^;&|]*PR-[0-9]+-review\.md|\b(cp|mv|install|truncate|touch|ln|rm|dd|rsync)\b[^;&|]*PR-[0-9]+-review\.md|open\([^)]*PR-[0-9]+-review\.md|write_text" <<<"$c"; then
      echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY review-file-shell | ${c:0:200}" >> $R/docs/coordination/unexecuted-cmd.log
      jq -n --arg r "已攔截：handoff/PR-<n>-review.md 是 review agent 的判定單，只有推進器開的 review tab 可以寫；其他角色不得以 shell 寫入、複製、移動或刪除（等於偽造判定）。" \
        '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'; exit 0
    fi
    grep -qE "$BAD" <<<"$c" || exit 0
    grep -qE "git( -C \S+)? (rm|mv)\b" <<<"$c" && exit 0
    grep -qE "(mkdir|touch|tee)[^;&|]*($BAD)|>>?\s*\S*($BAD)|\b(cp|mv|rsync)\b[^;&|]*\s\S*($BAD)\S*/?\s*($|[;&|])" <<<"$c" && deny "$c" ;;
esac
exit 0
