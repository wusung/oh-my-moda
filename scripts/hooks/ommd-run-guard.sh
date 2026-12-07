#!/usr/bin/env bash
# PreToolUse(Bash) hook：執行 ommd/omd 必須有 timeout 且限制輸出量，且不得在背景執行。只在 moda 工作階段生效。
# 起因：2026-12-04 20:09 swe-1030 執行 `printf ... | ommd --interactive`（無 timeout），ommd 讀到 EOF 後
#       無限重印提示選單，自動轉背景後輸出檔 5.4G 寫滿 borealis 的 tmpfs /tmp（issue-herdr T-048 回報 OOM）。
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || [ "${OMMD_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0   # moda 與 ommd-moda（swe-ommd）都受防護（2026-12-07 安全審查）
[ "$(jq -r '.tool_name // empty' <<<"$in")" = Bash ] || exit 0
c=$(jq -r '.tool_input.command // empty' <<<"$in")
bg=$(jq -r '.tool_input.run_in_background // false' <<<"$in")
# 只看「在命令位置執行」的 ommd/omd（含路徑，如 ./target/debug/ommd、~/.cargo/bin/omd），不管 rg/git 的參數
INV='(^|[;&|(]|\$\(|\btimeout\s+(-\S+\s+)*[0-9]+[smh]?|\benv(\s+\S+=\S*)*)\s*(\S*/)?(ommd|omd)(\s|$)'
grep -qE "$INV" <<<"$c" || exit 0
deny() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY ommd-run | ${c:0:200}" >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "已攔截：$1 規定：執行 ommd/omd 一律 \`timeout 30 <ommd 指令> </dev/null 2>&1 | head -100\`（互動模式用 printf 餵輸入時同樣要 timeout＋head），不得 run_in_background。原因：ommd 互動模式讀到 EOF 不結束會無限輸出（缺陷 D-002），2026-12-04 曾寫出 5.4G 檔案造成主機 OOM。" \
    '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}
[ "$bg" = true ] && deny "ommd/omd 不得在背景執行。"
grep -qE '\btimeout\s' <<<"$c" || deny "缺少 timeout。"
grep -qE '\|\s*(head|tail)\b|\|\s*grep\s+(-\S+\s+)*-m\s*[0-9]|\|\s*wc\b' <<<"$c" || deny "缺少輸出上限（| head／| tail／| grep -m N）。"
exit 0
