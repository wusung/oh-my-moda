#!/usr/bin/env bash
# PreToolUse(Write|Edit|Bash) hook：禁止寫入拼錯的目錄（oh-my-odda 等）。只在 moda 工作階段生效。
# 讀取、diff、git rm、git mv（移出錯誤目錄）放行，供整併使用。
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || [ "${OMMD_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0   # moda 與 ommd-moda（swe-ommd）都受防護（2026-12-07 安全審查）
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
    grep -qE "$BAD" <<<"$c" || exit 0
    grep -qE "git( -C \S+)? (rm|mv)\b" <<<"$c" && exit 0
    grep -qE "(mkdir|touch|tee)[^;&|]*($BAD)|>>?\s*\S*($BAD)|\b(cp|mv|rsync)\b[^;&|]*\s\S*($BAD)\S*/?\s*($|[;&|])" <<<"$c" && deny "$c" ;;
esac
exit 0
