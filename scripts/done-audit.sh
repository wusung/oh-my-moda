#!/usr/bin/env bash
# 每日稽核：backlog 標 Done 的 swe 任務，逐項以事實核對（不採信回報）。
# 範圍：Status=Done 且 handoff/ 有 <ID>-*swe-N.md、交接單建立於新流程（2026-12-03）之後。
# 檢查：①main 有含 ID 的程式碼 commit（oh-my-moda/crates）；標題沒帶 ID 時以 PR 紀錄合併改到 crates 或部署紀錄列有 ID 為準（scripts/py/done_facts.py）②main 有 docs/test-reports/<ID>.md
#       ③main 有 docs/qa/<ID>.md ④無殘留 worktree/分支 <ID>-* ⑤經整合：task PR 已合入（PR 紀錄 handoff/<ID>-merge-platform*.md 含 archive/）或 release tag 含該任務；舊流程：docs/integration/*.md 列有此 ID 或 release 交接單已送達
#       ⑥~/.local/state/oh-my-moda/deployed.json 記錄的部署 hash 包含該 ID 最後的程式碼 commit
#       ⑦驗收檔 docs/acceptance/<ID>.md 在 main 且 PM 判定 ACCEPTANCE PASS（qa 實測、PM 判定；skill reference/lifecycle.md 原 §4.2 C）
# 另：每次隨機抽 1 個未抽過的 Done 任務記入 qa-sample.log，由推進器推 lead 做獨立 QA 抽審（§4.2 D）。
# 出版線（2026-12-23）：①②③⑤⑥ 不成立時再以出版分支 PR／版本線 rc tag 判定（scripts/py/done_line.py）；④ 正式版未發的 backport 分支不算（py/done_branches.py）；
#   ⑦ 見 py/done_verdict.py；docs/coordination/done-audit-decisions-*.md 已裁決的同一組 ❌ 不計入（py/done_decided.py）。
# 產出 docs/coordination/done-audit.md；有不一致即通知 lead。用法：done-audit.sh [--no-notify]
set -u
. "$(dirname "$0")/lib-roles.sh"
OUT=$COORD/done-audit.md
SINCE=2026-12-03
ok() { [ "$1" = 0 ] && echo ✅ || echo ❌; }

ids=$(fdfind -t f --newer "$SINCE" -e md . "$HANDOFF_DIR" --max-depth 1 -x basename {} .md \
      | grep -oP '^[A-Z]+-[0-9]+[a-z]?(?=-.*swe-(?:[0-9]+|ommd)$)' | sort -u)
branches=$(git -C $ROOT branch --format='%(refname:short)')
bad=0; rows=""; done_ids=""
for id in $ids; do
  [ "$(backlog_status "$id")" = Done ] || continue
  { git -C $ROOT log main --oneline --grep "$id" -- oh-my-moda/crates oh-my-omda/crates | grep -q . || python3 -I "$(dirname "$0")/py/done_facts.py" --root "$ROOT" code "$id" >/dev/null || python3 -I "$(dirname "$0")/py/done_line.py" --root "$ROOT" code "$id" >/dev/null; }; c1=$?
  { on_main "docs/test-reports/$id.md" || python3 -I "$(dirname "$0")/py/done_line.py" --root "$ROOT" test "$id" >/dev/null; }; c2=$?
  { on_main "docs/qa/$id.md" || python3 -I "$(dirname "$0")/py/done_line.py" --root "$ROOT" qa "$id" >/dev/null; }; c3=$?
  left=$(grep -E "^$id-" <<<"$branches" | python3 -I "$(dirname "$0")/py/done_branches.py" --root "$ROOT" | tr '\n' ' '); [ -z "$left" ]; c4=$?   # 正式版未發的 <ID>-backport-v<X.Y.Z> 不算殘留
  rel=$HANDOFF_DIR/$id-release.md
  { python3 -I "$(dirname "$0")/py/done_facts.py" --root "$ROOT" merged "$id" >/dev/null || git -C $ROOT grep -qw -- "$id" main -- "$RS/docs/integration" 2>/dev/null || { [ -f "$rel" ] && release_received "$rel"; } || python3 -I "$(dirname "$0")/py/done_line.py" --root "$ROOT" merged "$id" >/dev/null; }; c5=$?
  { is_deployed "$id" || python3 -I "$(dirname "$0")/py/done_line.py" --root "$ROOT" deployed "$id" >/dev/null; }; c6=$?
  [ "$(python3 -I "$(dirname "$0")/py/done_verdict.py" --root "$ROOT" "$id")" = PASS ]; c7=$?   # qa 實測＋PM 判定 PASS（2026-12-06 起）；舊版本線 FAIL、後續版本 PASS 算 PASS（2026-12-23）；PM PASS 後 qa 對同一部署補測 PASS 仍算 PASS（2026-12-24）
  dec=$(python3 -I "$(dirname "$0")/py/done_decided.py" --root "$ROOT" "$id" $c1 $c2 $c3 $c4 $c5 $c6 $c7)   # lead 已裁決維持 Done 的同一組 ❌
  s=$((c1+c2+c3+c4+c5+c6)); [ $s -gt 0 ] && [ -z "$dec" ] && bad=$((bad+1))   # ⑦未驗收由推進器推 PM，不計入
  done_ids+="$id "
  rows+="| $id${dec:+（$dec）} | $(ok $c1) | $(ok $c2) | $(ok $c3) | $(ok $c4)${left:+ $left} | $(ok $c5) | $(ok $c6) | $(ok $c7) |"$'\n'
done

{ echo "# Done 稽核（$(date '+%F %T')，main $(git -C $ROOT rev-parse --short main)）"
  echo; echo "不一致項目（①～⑥）：$bad（不含 done-audit-decisions-*.md 已裁決維持 Done 的同一組 ❌）；⑦待 qa 實測／PM 判定由推進器處理"; echo
  echo "| ID | ①程式碼 commit | ②測試報告 | ③QA 報告 | ④無殘留分支 | ⑤已合入（PR 紀錄或 release tag；舊流程 integration／release 已送達） | ⑥已部署（deployed.json 含此 commit） | ⑦驗收判定 PASS |"
  echo "|---|---|---|---|---|---|---|---|"; printf '%s' "$rows"; } > "$OUT"
cat "$OUT"

if [ "$bad" -gt 0 ] && [ "${1:-}" != --no-notify ]; then
  herdr agent prompt "${RESIDENT[lead]}" "每日 Done 稽核（事實核對）：backlog 標 Done 的 swe 任務有 $bad 項不一致，見 $OUT（❌ 欄）。請逐項決定：改回 In Progress 並指派 swe 補齊，或附理由維持 Done。$NS" >/dev/null 2>&1 \
    && log audit "done-audit 不一致 $bad 項 → 通知 lead"
fi

# §4.2 D：隨機抽 1 個未抽過的 Done 任務做獨立 QA 抽審（推進器規則 7 推 lead）
SL=$COORD/qa-sample.log
pick=$(for i in $done_ids; do grep -qw -- "$i" "$SL" 2>/dev/null || qa_audited "$i" || echo "$i"; done | shuf -n1)
[ -n "$pick" ] && [ "${1:-}" != --no-notify ] && echo "$(date '+%F %T') sample $pick" >> "$SL" && log audit "QA 抽審抽中 $pick"
echo "QA 抽審：${pick:-（無可抽項目）}"
