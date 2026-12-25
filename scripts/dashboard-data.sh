#!/usr/bin/env bash
# 產生 workflow 現況的資料檔（CSV／JSON），供本機調度盤 scripts/dashboard-server.py（:8765）使用。claude.ai artifact「oh-my-moda Workflow 現況」2026-12-07 起停用（使用者：「停用 claude.ai」），不再上傳。
# 使用者 2026-12-06：「寫一個 dashboard 展現現在 workflow 的現況」。只讀：不改 git、不送 prompt、不讀憑證。
# 用法：bash scripts/dashboard-data.sh <輸出目錄>
# 產出：roles／pipeline／merges／backlog／events 各一份 .csv（第一列為欄名）與 .json（陣列）
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"   # plan_review_file／plan_review_done（下一版規劃，推進器規則 1e）
OUT=${1:?用法：$0 <輸出目錄>}; mkdir -p "$OUT"
now=$(date +%s)
emit() {   # 參數：名稱。stdin 為 JSON lines → 寫 <名稱>.csv 與 <名稱>.json（陣列）
  local a; a=$(jq -sc .); jq '.' <<<"$a" > "$OUT/$1.json"
  jq -r 'if length==0 then empty else (.[0]|keys_unsorted) as $k | ($k|@csv), (.[]|[.[$k[]]]|@csv) end' <<<"$a" > "$OUT/$1.csv"; }

# 1 各角色 tab：名稱、pane、執行程式、狀態、任務、階段
tabs=$(command herdr tab list --workspace $WS); panes=$(command herdr pane list --workspace $WS)
while IFS=$'\t' read -r tab label; do
  case "$label" in 1|watchdog) continue ;; esac
  pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  if is_ommd_pane "$pane"; then runner=ommd; st=$(ommd_status "$pane")
  else runner=moda; st=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent_status // "none"' <<<"$panes"); fi
  task=""; stage=""; detail=""
  if [[ "$label" =~ ^(rel-)?swe- ]]; then IFS=$'\t' read -r stage task detail <<<"$(swe_facts "$label")"; detail=${detail:0:160}; fi
  case "$label" in lead|architect|pm|sa|triage|platform) kind=常駐 ;; swe-ommd) kind=常駐（ommd） ;; swe-*) kind=swe ;; rel-*) kind=出版臨時 ;; *) kind=其他 ;; esac
  jq -nc --arg r "$label" --arg k "$kind" --arg p "$pane" --arg x "$runner" --arg s "$st" --arg t "$task" --arg g "$stage" --arg d "$detail" \
    '{role:$r,kind:$k,pane:$p,runner:$x,status:$s,task:$t,stage:$g,detail:$d}'
done < <(jq -r '.result.tabs[]|"\(.tab_id)\t\(.label)"' <<<"$tabs") | emit roles

# 2 合併單：狀態（pending／fail／unknown／done）、等候分鐘
for mr in $(ls -tr "$HANDOFF_DIR"/*-merge-platform.md 2>/dev/null); do
  IFS=$'\t' read -r mst mid mfact <<<"$(merge_facts "$mr")"
  pushed=""; pf=$COORD/.pump/lead-merge-unknown-$mid; [ "$mst" = unknown ] && [ -f "$pf" ] && pushed=$(date -d "@$(stat -c %Y "$pf")" +'%m-%d %H:%M')
  jq -nc --arg t "$mid" --arg s "$mst" --argjson a $(( (now - $(stat -c %Y "$mr")) / 60 )) --arg d "${mfact:0:160}" --arg p "$pushed" \
    '{task:$t,state:$s,age_min:$a,detail:$d,pushed:$p}'
done | emit merges

# 3 出版線：部署、main、未出版、批次、出版（2026-12-07 develop 退役：main 主幹＋release 分支）
dep=$HOME/.local/state/oh-my-moda/deployed.json
lt=$(git -C $ROOT for-each-ref --sort=-creatordate --count=1 --format='%(refname:short)' 'refs/tags/v*')   # 上一次出版（rc 或正式）
ahead=$(git -C $ROOT rev-list --count --no-merges "$lt..main" -- oh-my-moda/crates)
files=$(git -C $ROOT diff --name-only "$lt" main -- '*.rs' | wc -l)
bo=$(batch_open); bo=${bo:+$(basename "$bo" -platform.md)}
lastb=$(ls -t $ROOT/docs/batches/*.md 2>/dev/null | head -1); lastb=${lastb:+$(basename "$lastb" .md)}
ig=$(rg '\[release\] (PASS|FAIL)' "$LOG" | tail -1)
igv=$(sed -E 's/.*\[release\] ([A-Z]+).*/\1/' <<<"$ig"); igd=${ig:0:200}
# FAIL 只在 main 的程式碼沒再變動時才算數（使用者 2026-12-06：「過期了就不應該出現了」）
if [ "$igv" = FAIL ] && [ -n "$(find "$COORD" -maxdepth 1 -name .release-failed -newermt "$(git -C $ROOT log -1 --format=%cI main -- oh-my-moda/crates)" 2>/dev/null)" ]; then :; elif [ "$igv" = FAIL ]; then igv=過期; igd="上次出版失敗後 main 的程式碼已更新，等下一次出版（${ig:0:19}）"; fi
# 已部署的 rc 若已在同一 commit 打了正式版，對外顯示正式版號（使用者 2026-12-08：「已經出版 0.1.4 了，這邊還顯示 rc」）
dsv=$(jq -r '.semver // ""' $dep); dv=$([ -n "$dsv" ] && echo "v$dsv" || jq -r .hash $dep); dnote=""
if [[ $dsv == *-rc.* ]] && fc=$(git -C $ROOT rev-parse -q --verify "refs/tags/v${dsv%-rc.*}^{commit}") && [ "$fc" = "$(git -C $ROOT rev-parse -q --verify "refs/tags/v$dsv^{commit}")" ]; then
  dnote="正式版（與 v$dsv 同一 commit）　"; dv="v${dsv%-rc.*}"; fi
{
  jq -nc --arg v "$dv" --arg n "$dnote" --arg d "$(jq -r '"\(.time)　\(if (.semver // "") != "" then "部署 "+.hash else "版號未啟用（此版不含 SEMVER 程式），部署 "+.hash end)　任務 \(.tasks)"' $dep)" '{key:"已部署版本",value:$v,detail:($n+$d)}'
  jq -nc --arg v "$(git -C $ROOT log -1 --format=%h main)" --arg d "$(git -C $ROOT log -1 --format='%cd　%s' --date=format:'%m-%d %H:%M' main | cut -c1-120)" '{key:"main",value:$v,detail:$d}'
  jq -nc --arg v "${lt:-無}" --arg d "$(git -C $ROOT log -1 --format='%cd　%s' --date=format:'%m-%d %H:%M' "$lt" 2>/dev/null | cut -c1-120)" '{key:"上次出版",value:$v,detail:$d}'
  jq -nc --arg v "$ahead" --arg d "main 上 $lt 之後還沒出版的程式碼 commit；改到的 .rs 檔 $files 個" '{key:"待出版 commit",value:$v,detail:$d}'
  jq -nc --arg v "${bo:-無}" --arg d "最近完成的批次報告：${lastb:-無}" '{key:"進行中批次",value:$v,detail:$d}'
  jq -nc --arg v "$igv" --arg d "$igd" '{key:"最近出版",value:$v,detail:$d}'
} | emit pipeline

# 4 backlog 各狀態數量
rg -oP '^\|[^|]*\|[^|]*\|[^|]*\|\s*\K(Pending-Impact|Pending|In Progress|Deployed|Verified|Done|Redo|Deferred|Superseded)(?=\s*\|)' "$BACKLOG" \
  | sort | uniq -c | while read -r n s; do jq -nc --arg s "$s" --argjson n "$n" '{status:$s,count:$n}'; done | emit backlog

# 5 最近 40 筆事件（patrol.log）
tail -40 "$LOG" | tac | while IFS= read -r l; do
  jq -nc --arg t "${l:0:19}" --arg g "$(sed -nE 's/^[^[]*\[([^]]+)\].*/\1/p' <<<"$l")" --arg m "$(sed -E 's/^[^]]*\] //' <<<"$l" | cut -c1-220)" '{time:$t,tag:$g,message:$m}'
done | emit events

# 5b 整合與批次紀錄：從整份 patrol.log 取最近 20 筆（最近 40 筆事件常被其他事件擠掉）
rg '\[(integrate|batch)\]' "$LOG" | tail -20 | tac | while IFS= read -r l; do
  jq -nc --arg t "${l:0:19}" --arg g "$(sed -nE 's/^[^[]*\[([^]]+)\].*/\1/p' <<<"$l")" --arg m "$(sed -E 's/^[^]]*\] //' <<<"$l" | cut -c1-220)" '{time:$t,tag:$g,message:$m}'
done | emit integrations
# 6 backlog 逐項（依檔案順序＝PM 排序）：ID、來源、項目、狀態、優先度（使用者 2026-12-06：「dashboard 要提供清單」）
rg '^\|' "$BACKLOG" | jq -Rc 'split("|") | map(gsub("^\\s+|\\s+$"; "")) as $c
  | select(($c[4] // "") | test("^(Pending-Impact|Pending|In Progress|Deployed|Verified|Done|Redo|Deferred|Superseded)$"))
  | {id:$c[1], source:$c[2], item:($c[3][0:120]), status:$c[4], priority:($c[5] // "")}' | emit backlog_items

# 7 main 上還沒出版的程式碼 commit（最多 40 筆）
git -C $ROOT log --no-merges --format='%h%x09%cd%x09%s' --date=format:'%m-%d %H:%M' "$lt..main" -- oh-my-moda/crates | head -40 \
  | jq -Rc 'split("\t") | {hash:.[0], time:.[1], subject:(.[2][0:140])}' | emit dev_commits

# 8 進行中批次所含的任務（批次交接單列出的合併單）
if [ -n "$bo" ]; then rg -o '[A-Za-z0-9_-]+-merge-platform\.md' "$HANDOFF_DIR/$bo-platform.md" | sed 's/-merge-platform\.md$//' | sort -u \
  | jq -Rc --arg b "$bo" '{batch:$b, task:.}'; fi | emit batch_tasks
# 9 版號（使用者 2026-12-07：「應該沒有 develop，而是要有多版號」「本來就可以多版本出版」「還要考慮 hotfix」）：
#   每個版號一列——正式版／待正式（功能凍結）／凍結但 rc.1 尚未成功（切點紀錄，使用者 2026-12-08：第一次切 rc 即凍結）／hotfix／開放線；
#   狀態與任務以 release.sh --lines 為準
dep=$(jq -r '.semver // ""' "$HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null)
lines=$(bash "$ROOT/scripts/release.sh" --lines 2>/dev/null)
{ for v in $( { git -C $ROOT tag -l 'v*' | sed -E 's/^v//; s/-rc\.[0-9]+$//'; cut_versions; } | sort -uV | tail -10); do
    rcs=$(git -C $ROOT tag -l "v$v-rc.*" | sort -V); last=$(tail -1 <<<"$rcs"); n=$(grep -c . <<<"$rcs")
    final=$(git -C $ROOT rev-parse -q --verify "refs/tags/v$v" >/dev/null && echo yes)
    hf=$(grep -qxF "$v" "$HOME/.local/state/oh-my-moda/release/hotfix-lines" 2>/dev/null && echo yes)   # hotfix 身分以出版帳本為準，不看分支
    when=""; [ -n "$final$last" ] && when=$(git -C $ROOT for-each-ref --format='%(creatordate:format:%m-%d %H:%M)' "refs/tags/$([ -n "$final" ] && echo "v$v" || echo "$last")")
    [ -z "$when" ] && { ct=$(cut_record "$v" 2>/dev/null | awk '$1=="#" && $2=="time" {print $3; exit}'); [ -n "$ct" ] && when=$(date -d "$ct" '+%m-%d %H:%M' 2>/dev/null); }
    rep="$ROOT/docs/releases/$last.md"; tasks=$(grep -oP '^- 任務：\K.*' "$rep" 2>/dev/null); fx=$(grep -oP '^- 凍結排除：\K\S.*?(?=（|$)' "$rep" 2>/dev/null)
    ln=$(grep -P "^LINE ${v//./\\.} " <<<"$lines")
    [ -n "$ln" ] && { tasks=$(grep -oP 'tasks=\K\S*' <<<"$ln" | tr ',' ' '); fx=$(grep -oP 'deferred=\K\S*' <<<"$ln" | tr ',' ' '); }
    rf=$( [ -z "$final" ] && ls -t "$HANDOFF_DIR"/RELEASE-fail-v$v-rc.*-triage.md 2>/dev/null | head -1); rst=""   # 未處理的出版失敗單（處理完會移到 archive）
    [ -n "$rf" ] && rst="$(basename "$rf" -triage.md | sed 's/^RELEASE-fail-//') 出版失敗，交 triage"
    if [ -n "$final" ]; then st="正式版${hf:+（hotfix）}"; elif [ -n "$hf" ]; then st="hotfix 候選版"; elif [ -n "$last" ]; then st="待正式（功能凍結）"
    elif grep -qP "^LINE ${v//./\\.} mainline .*\brc1=pending\b" <<<"$lines"; then st="候選中（rc.1 尚未成功，已凍結）"
    elif cut_record "$v" >/dev/null 2>&1; then st="已凍結（rc.1 尚未成功；已放棄或不在待正式線）"; else st="—"; fi
    slot=""; [[ $dep == $v-rc.* ]] && slot="主執行檔 $dep"; [ -n "$slot" ] && [ -n "$final" ] && slot="主執行檔（正式版 v$v＝$dep 同一 commit）"; [ "$dep" = "$v" ] && slot="主執行檔（正式版 v$v，GitHub Release asset）"
    [ -z "$slot" ] && [ -z "$final" ] && [ -f "$HOME/.local/state/oh-my-moda/lines/v$v/deployed.json" ] && slot="並行槽 $(jq -r '.semver' "$HOME/.local/state/oh-my-moda/lines/v$v/deployed.json")"
    jq -nc --arg v "v$v" --arg st "$st" --arg rc "${last#v}" --argjson n "${n:-0}" --arg at "$when" --arg dep "$slot" \
      --arg t "${tasks:-}" --arg fx "${fx:-}" --arg rs "$rst" '{version:$v, state:$st, latest_rc:$rc, rc_count:$n, time:$at, deployed:$dep, tasks:$t, frozen_out:$fx, rc_fail:$rs}'
  done | tac
  # 開放線（新功能進這一版，尚未出 rc）：一律列出（沒有任務也列），附下一版規劃狀態（推進器規則 1e）
  ov=$(grep -oP '^LINES .*\bopen=v\K[0-9]+\.[0-9]+\.[0-9]+' <<<"$lines")
  if [ -n "$ov" ]; then
    ol=$(grep -P "^LINE ${ov//./\\.} open " <<<"$lines"); pf=$(plan_review_file "$ov")
    if plan_review_done "$ov"; then pst="已規劃（PM 完成，可切 rc.1）"; elif [ -f "$pf" ]; then pst="規劃中：等 PM 寫 規劃完成（$(basename "$pf")）"; else pst="待規劃：推進器將建 $(basename "$pf") 推 PM"; fi
    rf=$(ls -t "$HANDOFF_DIR"/RELEASE-fail-v$ov-rc.*-triage.md 2>/dev/null | head -1)   # 未處理的出版失敗單（處理完會移到 archive）
    rst=""; [ -n "$rf" ] && rst="$(basename "$rf" -triage.md | sed 's/^RELEASE-fail-//') 出版失敗，交 triage"
    jq -nc --arg v "v$ov" --arg t "$(grep -oP 'tasks=\K\S*' <<<"$ol" | tr ',' ' ')" --arg p "$pst" --arg rs "$rst" \
      '{version:$v, state:"開發中（下一版，尚未出 rc）", latest_rc:"", rc_count:0, time:"", deployed:"", tasks:$t, frozen_out:"", plan:$p, rc_fail:$rs}'
  fi
} | emit versions

# 10 工作歸屬稽核（推進器規則 15）：未結工作／STALE／ORPHAN／過期合併單（work_audit.py jsonl：只讀 gh 快取，不連網、不寫檔）
python3 -I "$ROOT/scripts/py/work_audit.py" --root "$ROOT" jsonl 2>/dev/null | emit workaudit
# 11 task PR 上線觀察指標（2026-12-10 C7）：open task／fix PR 數（推進器 worker 上一輪結果）、24 小時內合入數（.pump/task-landed-*）
python3 -I -B "$ROOT/scripts/py/pr_pump.py" --root "$ROOT" metrics 2>/dev/null | emit taskpr
echo "DASHBOARD-DATA $OUT $(date '+%F %T')"
