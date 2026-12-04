#!/usr/bin/env bash
# 每日稽核：backlog 標 Done 的 swe 任務，逐項以事實核對（不採信回報）。
# 範圍：Status=Done 且 handoff/ 有 <ID>-*swe-N.md、交接單建立於新流程（2026-12-03）之後。
# 檢查：①main 有含 ID 的程式碼 commit（oh-my-moda/crates 或舊名 oh-my-omda/crates）②main 有 docs/test-reports/<ID>.md
#       ③main 有 docs/qa/<ID>.md ④無殘留 worktree/分支 <ID>-* ⑤release 交接單存在且 platform 已收到
#       ⑥~/.local/state/oh-my-moda/deployed.json 記錄的部署 hash 包含該 ID 最後的程式碼 commit
# 產出 docs/coordination/done-audit.md；有不一致即通知 lead。用法：done-audit.sh [--no-notify]
set -u
. "$(dirname "$0")/lib-roles.sh"
OUT=$COORD/done-audit.md
SINCE=2026-12-03
ok() { [ "$1" = 0 ] && echo ✅ || echo ❌; }

ids=$(fdfind -t f --newer "$SINCE" -e md . "$HANDOFF_DIR" --max-depth 1 -x basename {} .md \
      | grep -oP '^[A-Z]+-[0-9]+[a-z]?(?=-.*swe-[0-9]+$)' | sort -u)
branches=$(git -C $ROOT branch --format='%(refname:short)')
bad=0; rows=""
for id in $ids; do
  rg -q "^\|\s*$id\s*\|[^|]*\|\s*Done\s*\|" "$BACKLOG" || continue
  git -C $ROOT log main --oneline --grep "$id" -- oh-my-moda/crates oh-my-omda/crates | grep -q .; c1=$?
  on_main "docs/test-reports/$id.md"; c2=$?
  on_main "docs/qa/$id.md"; c3=$?
  left=$(grep -E "^$id-" <<<"$branches" | tr '\n' ' '); [ -z "$left" ]; c4=$?
  rel=$HANDOFF_DIR/$id-release.md; c5=1
  [ -f "$rel" ] && rg -l --fixed-strings "請執行 $rel" $(transcript_dirs) -g '*.jsonl' 2>/dev/null \
    | xargs -r jq -c --arg r "請執行 $rel" 'select(.type=="user" and (.message.content|type)=="string" and (.message.content|contains($r)))' 2>/dev/null | grep -q . && c5=0
  dep=$(jq -r .hash ~/.local/state/oh-my-moda/deployed.json 2>/dev/null); c6=1
  last=$(git -C $ROOT log main -1 --format=%h --grep "$id" -- oh-my-moda/crates oh-my-omda/crates)
  [ -n "$dep" ] && [ -n "$last" ] && git -C $ROOT merge-base --is-ancestor "$last" "$dep" 2>/dev/null && c6=0
  s=$((c1+c2+c3+c4+c5+c6)); [ $s -gt 0 ] && bad=$((bad+1))
  rows+="| $id | $(ok $c1) | $(ok $c2) | $(ok $c3) | $(ok $c4)${left:+ $left} | $(ok $c5) | $(ok $c6) |"$'\n'
done

{ echo "# Done 稽核（$(date '+%F %T')，main $(git -C $ROOT rev-parse --short main)）"
  echo; echo "不一致項目：$bad"; echo
  echo "| ID | ①程式碼 commit | ②測試報告 | ③QA 報告 | ④無殘留分支 | ⑤release 已送達 platform | ⑥已部署（deployed.json 含此 commit） |"
  echo "|---|---|---|---|---|---|---|"; printf '%s' "$rows"; } > "$OUT"
cat "$OUT"

if [ "$bad" -gt 0 ] && [ "${1:-}" != --no-notify ]; then
  herdr agent prompt "${RESIDENT[lead]}" "每日 Done 稽核（事實核對）：backlog 標 Done 的 swe 任務有 $bad 項不一致，見 $OUT（❌ 欄）。請逐項決定：改回 In Progress 並指派 swe 補齊，或附理由維持 Done。$NS" >/dev/null 2>&1 \
    && log audit "done-audit 不一致 $bad 項 → 通知 lead"
fi
