#!/usr/bin/env bash
# 重啟 moda 角色 tab（換 model／換 cwd 時用），保留對話：等 agent 閒置 → /exit → 複製 transcript 到新 cwd 的專案目錄 → moda --resume。
# 用法：restart-tabs.sh [label...]（預設：lead architect pm sa triage platform、所有 swe-N，與出版專用臨時 tab rel-triage／rel-pm／rel-swe-N）。結果每行 OK/FAIL 寫到 stdout。
# 不打斷工作中的 agent：最多等 WAIT 秒（預設 600），逾時列為 FAIL 由使用者手動處理。
set -u
ROOT=/home/ubuntu/Workspace/oh-my-moda; NEWCWD=$ROOT/oh-my-moda; WS=wD; WAIT=${WAIT:-600}
PROJ=$HOME/.claude/projects
enc() { echo "$1" | sed 's#[/.]#-#g'; }
tabs=$(herdr tab list --workspace $WS); panes=$(herdr pane list --workspace $WS)
labels=${*:-$(jq -r '.result.tabs[]|.label|select(test("^(lead|architect|pm|sa|triage|platform|(rel-)?swe-[0-9]+|rel-triage|rel-pm)$"))' <<<"$tabs")}   # bash-ok: 既有行只放寬 label regex（補 triage 與出版臨時 tab）

restart_one() {
  local L=$1 T P A S cwd new i st cmd=moda
  [[ $L =~ ^(architect|lead)$ ]] && cmd=moda-opus   # 固定用 Opus（使用者 2026-12-26 architect、2026-12-27 lead）；swe 只用 moda（NIM）
  T=$(jq -r --arg l "$L" '.result.tabs[]|select(.label==$l)|.tab_id' <<<"$tabs")
  P=$(jq -r --arg t "$T" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  A=$(herdr agent get "$P" 2>/dev/null | jq -c '.result.agent // empty')
  [ -z "$A" ] && { echo "FAIL $L $P 沒有 agent"; return; }
  S=$(jq -r '.agent_session.value' <<<"$A"); cwd=$(jq -r '.cwd|sub(" \\(deleted\\)$";"")' <<<"$A")
  # swe 留在原 cwd（已是新目錄或其 worktree）；常駐角色的舊 cwd（oh-my-omda 已刪）換到新目錄
  new=$cwd; [ -d "$cwd" ] || new=$NEWCWD
  # 1 等閒置（不打斷工作中的 agent）
  herdr agent wait "$P" --timeout $((WAIT*1000)) >/dev/null 2>&1
  st=$(herdr agent get "$P" | jq -r '.result.agent.agent_status')
  case "$st" in idle|done) ;; *) echo "FAIL $L $P 狀態 $st（等了 ${WAIT}s 未閒置）session=$S cwd=$new"; return ;; esac
  # 2 transcript 複製到新 cwd 的專案目錄（--resume 依 cwd 找 session）
  local src dst; src=$(ls $PROJ/*/"$S".jsonl 2>/dev/null | head -1); dst=$PROJ/$(enc "$new")
  [ -n "$src" ] || { echo "FAIL $L $P 找不到 transcript $S"; return; }
  mkdir -p "$dst"; [ "$(dirname "$src")" = "$dst" ] || cp -p "$src" "$dst/"
  # 3 結束舊 agent（有背景工作時 /exit 會停掉它們：2026-12-31 swe-20262792 的放行測試）
  local B; B=$(python3 -I "$ROOT/scripts/py/swe_close.py" idle-check "$P") || { echo "SKIP $L $P 有背景工作（$B），未重啟"; return; }
  herdr agent prompt "$P" "/exit" >/dev/null 2>&1
  for i in $(seq 30); do herdr agent get "$P" 2>/dev/null | jq -e '.result.agent' >/dev/null || break; sleep 2; done
  herdr agent get "$P" 2>/dev/null | jq -e '.result.agent' >/dev/null && { echo "FAIL $L $P /exit 後 agent 仍在 session=$S"; return; }
  # 4 以新 model 接回對話
  herdr pane run "$P" "cd $new && $cmd --resume $S" >/dev/null 2>&1
  for i in $(seq 60); do st=$(herdr agent get "$P" 2>/dev/null | jq -r '.result.agent.agent_status // "none"'); [ "$st" = idle ] || [ "$st" = done ] && break; sleep 3; done
  if [ "$st" = idle ] || [ "$st" = done ]; then
    m=$(herdr pane read "$P" --source recent-unwrapped --lines 40 2>/dev/null | grep -oE 'Nemotron[^ │]*|Mistral[^ │]*|gpt-oss[^ │]*|gemma[^ │]*' | tail -1)
    echo "OK   $L $P session=$S cwd=$new model=${m:-?}"
  else echo "FAIL $L $P 重啟後狀態 $st（指令：cd $new && $cmd --resume $S）"; fi
}
for L in $labels; do restart_one "$L" & done; wait
