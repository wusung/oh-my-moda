#!/usr/bin/env bash
# 出版（取代 integrate.sh；使用者 2026-12-07：「規畫出版前先定好版號，把要出版的 commit 拉進這個版號。確認合併測試後，就 release 此版本。
#   然後 qa 通過後…」→ 採 main 主幹＋release 分支，develop 退役；版本標記用 semver pre-release：候選版 vX.Y.Z-rc.N，qa 整版通過才打 vX.Y.Z）。
# 流程：版號（PM 計畫 docs/releases/next.md，沒有就自動 PATCH）→ 從 main 切 release/v<版號>（worktree $ROOT-wt/release-v<版號>）
#       → revert 計畫排除的任務 → cargo build＋test --workspace --no-fail-fast → 部署此 release commit（deploy-ommd.sh，tag v<版號>）
#       → 報告 docs/releases/v<版號>-rc.N.md（main）→ 背景 push-remote.sh。qa 回歸整版通過後由 regress-acceptance.sh 在同一 commit 打 v<版號>（對外版本）。
# 版號：PM 計畫 → 用計畫的 X.Y.Z；否則有「已出 rc 但尚未正式」的版號就沿用（rc 加一），沒有就最新正式版升 PATCH。
# 計畫檔 docs/releases/next.md（PM 寫，可省略）：
#   **版號：** 0.2.0          （省略＝沿用未正式的 rc 版號，或最新正式版升 PATCH）
#   **排除：** SA-011 SA-062   （省略＝main 上所有已合入的任務都出版）
#   正式版（qa 通過）打上後計畫檔才算用完：regress-acceptance.sh 把它移到 docs/releases/v<版號>-plan.md。
# 觸發：batch-done.sh（批次合入 main 後）、推進器規則 1（main 有未出版的程式碼且沒有批次進行中）；也可手動執行。
#   --dry-check：只判斷要不要出版（印 RELEASE SKIP … 或 RELEASE WOULD-RUN），不動任何東西。
# 最後一行：RELEASE PASS v<版號>-rc.N <hash> | RELEASE FAIL <原因> | RELEASE SKIP <原因>
#   FAIL（revert 衝突／build／test）：寫 handoff/RELEASE-fail-v<版號>-triage.md（卡出版，推進器規則 3d 優先）；同一個 main 程式碼狀態不重跑。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
OUT=$COORD/release-last.log
say() { echo "== $*"; log release "$*"; }
CODE=("$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock")
PLAN=$ROOT/docs/releases/next.md
TASK_RE='\b[A-Z]+-[0-9]+[a-z]?\b'
plan_field() { grep -oP "^\s*(?:[-*]\s*)?\*\*$1(?:：\*\*|:\*\*|\*\*\s*[：:])\s*\K.*" "${2:-$PLAN}" 2>/dev/null | head -1; }   # 容許「- **版號：**」「**版號:**」「**版號**：」（審查 C6）
# 出版頻率由 lead／PM 決定（使用者 2026-12-07：「出版頻率 由 lead/pm 決定。」），寫在 docs/releases/cadence.md；沒寫用預設（候選版間隔 120 分鐘、正式版每天 18 點後）
CAD=$ROOT/docs/releases/cadence.md
RELEASE_MIN_INTERVAL=${RELEASE_MIN_INTERVAL:-$(( $(plan_field 候選版最短間隔（分鐘） "$CAD" | grep -oP '^\d+' || echo 120) * 60 ))}
PROMOTE_AFTER=${PROMOTE_AFTER:-$(plan_field 正式版時間（每天幾點後） "$CAD" | grep -oP '^\d+' || echo 18)}
finals=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -V)
lastfinal=$(tail -1 <<<"$finals"); lastfinal=${lastfinal:-v0.1.0}
last=$(git -C $ROOT for-each-ref --sort=-taggerdate --sort=-creatordate --count=1 --format='%(refname:short)' 'refs/tags/v*'); last=${last:-$lastfinal}   # 上一次出版（rc 或正式）
M=$(git -C $ROOT rev-parse --short main)

# ── --promote：正式版（使用者 2026-12-07「依你的建議處理」：正式版每天一版）──────────────────────
#   條件全部成立才在候選版同一 commit 打 vX.Y.Z：①部署中的是 rc 且尚無同版正式版 ②今天還沒打過正式版、且已過 PROMOTE_AFTER 點（預設 18）
#   ③該部署 hash 的回歸報告存在且沒有新失敗 ④本版任務在 backlog 都已判定（Done 或 Redo；Redo＝單一任務 FAIL，不擋正式版）。
#   最後一行：PROMOTE PASS v<版號> | PROMOTE WAIT <原因> | PROMOTE SKIP <原因>
if [ "${1:-}" = --promote ]; then
  exec 9>"$COORD/.release.lock"; flock -n 9 || { echo "PROMOTE SKIP 出版進行中"; exit 0; }
  SV=$(jq -r '.semver // ""' "$STAMP" 2>/dev/null); H=$(jq -r '.hash // ""' "$STAMP" 2>/dev/null)
  [[ $SV =~ ^([0-9]+\.[0-9]+\.[0-9]+)-rc\.[0-9]+$ ]] || { echo "PROMOTE SKIP 部署中的不是候選版（${SV:-無版號}）"; exit 0; }
  FV=${BASH_REMATCH[1]}
  git -C $ROOT rev-parse -q --verify "refs/tags/v$FV" >/dev/null && { echo "PROMOTE SKIP v$FV 已是正式版"; exit 0; }
  [ "${2:-}" = --now ] || {
    [ "$(date +%-H)" -ge "$PROMOTE_AFTER" ] || { echo "PROMOTE WAIT 每天 $PROMOTE_AFTER:00 後才打正式版"; exit 0; }
    for t in $finals; do [ "$(git -C $ROOT for-each-ref --format='%(taggerdate:short)' "refs/tags/$t")" = "$(date +%F)" ] && { echo "PROMOTE WAIT 今天已打過正式版 $t"; exit 0; }; done; }
  REL=$RS/docs/bootstrap/regress-$H.md
  rt=$(git -C $ROOT show "main:$REL" 2>/dev/null | tail -1)
  [ -n "$rt" ] || { echo "PROMOTE WAIT $H 的回歸還沒跑完"; exit 0; }
  [[ $rt == "REGRESS PASS" || $rt == *"新出現：無）" ]] || { echo "PROMOTE WAIT 回歸有新失敗（$rt），等 triage 修正後的候選版"; exit 0; }
  ids=$(grep -oP '^- 任務：\K.*' "$ROOT/docs/releases/v$SV.md" 2>/dev/null | grep -oP "$TASK_RE" | sort -u)
  open=""; for i in $ids; do st=$(rg -m1 "^\|\s*$i\s*\|" "$BACKLOG" | grep -oP '\b(Done|Redo)\b' | head -1); [ -n "$st" ] || open+="$i "; done
  [ -z "$open" ] || { echo "PROMOTE WAIT 本版任務尚未驗收判定：${open% }"; exit 0; }
  OMMD_RELEASE_TAG=1 git -C $ROOT tag -a "v$FV" -m "ommd v$FV 正式版（候選版 v$SV；回歸 $REL；本版任務皆已驗收判定）" "$H" || { echo "PROMOTE FAIL 打 tag 失敗"; exit 1; }
  log release "正式版 v$FV ← v$SV（$H）"
  printf '\n- 正式版 v%s（%s）：回歸 %s 沒有新失敗，本版任務皆已驗收判定（%s）\n' "$FV" "$(date '+%F %T')" "$REL" "$(tr '\n' ' ' <<<"$ids")" >> "$ROOT/docs/releases/v$SV.md"
  PF=()
  if git -C $ROOT ls-files --error-unmatch "$PLAN" >/dev/null 2>&1; then
    pv=$(plan_field 版號 | grep -oP '[0-9]+\.[0-9]+\.[0-9]+')
    { [ -z "$pv" ] || [ "$pv" = "$FV" ]; } && git -C $ROOT mv "$PLAN" "$ROOT/docs/releases/v$FV-plan.md" && PF=(docs/releases/next.md "docs/releases/v$FV-plan.md")
  fi
  git -C $ROOT commit -q -m "release: 正式版 v$FV（候選版 v$SV）" -- "docs/releases/v$SV.md" "${PF[@]}" >/dev/null 2>&1 || true
  setsid bash $ROOT/scripts/push-remote.sh >"$COORD/push-last.log" 2>&1 </dev/null 9>&- &
  command herdr agent prompt "${RESIDENT[lead]}" "正式版 v$FV：候選版 v$SV 回歸沒有新失敗、本版任務皆已驗收判定，已打 tag v$FV（對外版本）。$NS" >/dev/null 2>&1
  command herdr agent prompt "${RESIDENT[pm]}" "正式版 v$FV 已打（候選版 v$SV）。請照 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-NOTES-procedure-pm.md 在 changelog 補正式版標記。$NS" >/dev/null 2>&1
  echo "PROMOTE PASS v$FV $H"; exit 0
fi

[ "${1:-}" = --dry-check ] || { exec 9>"$COORD/.release.lock"; flock -n 9 || { echo "RELEASE SKIP 已有出版在跑"; exit 0; }; }
# 只比程式碼：main 的程式碼與上一次出版相同就不出版（main 每 5 分鐘有文件 commit）
git -C $ROOT diff --quiet "$last" main -- "${CODE[@]}" && { echo "RELEASE SKIP main 的程式碼與 $last 相同"; exit 0; }
CT=$( { git -C $ROOT rev-parse "${CODE[@]/#/main:}" 2>/dev/null; cat "$PLAN" 2>/dev/null; } | sha1sum | cut -c1-40)   # 程式碼＋計畫指紋
grep -qxF "$CT" "$COORD/.release-failed" 2>/dev/null && { echo "RELEASE SKIP main 程式碼狀態 ${CT:0:7} 先前出版失敗，等修正"; exit 0; }
grep -qxF "$CT" "$COORD/.release-done" 2>/dev/null && { echo "RELEASE SKIP 同一程式碼＋計畫已出版過（排除任務時 rc 與 main 不同，審查 P0-3）"; exit 0; }
# 出版間隔（使用者 2026-12-07「依你的建議處理」：候選版最多每 RELEASE_MIN_INTERVAL 秒一次，預設 2 小時，期間的批次合成一版）
#   例外（hotfix）：上一次出版失敗或回歸有新失敗（有未處理的 RELEASE-fail／REGRESS 單）、或 RELEASE_NOW=1
lt_ts=$(git -C $ROOT for-each-ref --format='%(taggerdate:unix)%(creatordate:unix)' "refs/tags/$last" | grep -oP '^\d{10}'); lt_ts=${lt_ts:-0}
hot=$(find "$HANDOFF_DIR" -maxdepth 1 \( -name 'RELEASE-fail-*-triage.md' -o -name 'REGRESS-*-triage.md' \) -newermt "@$lt_ts" 2>/dev/null | head -1)
wait_s=$(( lt_ts + $RELEASE_MIN_INTERVAL - $(date +%s) ))
[ "$wait_s" -le 0 ] || [ -n "$hot" ] || [ -n "${RELEASE_NOW:-}" ] || { echo "RELEASE SKIP 距上一版 $last 未滿 $(( $RELEASE_MIN_INTERVAL/60 )) 分鐘（還要 $((wait_s/60)) 分鐘；hotfix 例外）"; exit 0; }

ver=$(plan_field 版號 | grep -oP '^v?\K[0-9]+\.[0-9]+\.[0-9]+')
excl=$(plan_field 排除 | grep -oP "$TASK_RE" | sort -u | tr '\n' ' ')
# 尚未正式的 rc 版號：只看大於最新正式版者（被 PM 改版號而放棄的舊 rc 不沿用，審查 P1-2）
pend=$(git -C $ROOT tag -l 'v*-rc.*' | sed -E 's/^v//; s/-rc\.[0-9]+$//' | sort -uV | while read -r x; do
         git -C $ROOT rev-parse -q --verify "refs/tags/v$x" >/dev/null && continue
         [ "$(printf '%s\n%s\n' "${lastfinal#v}" "$x" | sort -V | tail -1)" = "$x" ] && [ "$x" != "${lastfinal#v}" ] && echo "$x"; done | tail -1)
if [ -n "$ver" ]; then src="PM 計畫 $PLAN"
elif [ -n "$pend" ]; then ver=$pend; src="沿用尚未正式的 v$pend"
else IFS=. read -r MA MI PA <<<"${lastfinal#v}"; ver=$MA.$MI.$((PA+1)); src="自動 PATCH（$lastfinal → v$ver）"; fi
# 功能凍結（使用者 2026-12-07：「當版本進入有 rc 時，就不應該加新功能，新功能應該在下一個版本加」）：
#   本版號已有 rc → 任務只限「已出過的 rc 列出的任務」（之後同一 Task ID 的修正照常納入）；其他新合入的任務自動排除（revert），
#   記為「凍結排除」，正式版後自動列入下一版。PM 要破例納入：計畫檔 **納入：** <TaskID…>（寫明理由）。
frozen=""; fexcl=""
if ls "$ROOT"/docs/releases/v$ver-rc.*.md >/dev/null 2>&1; then
  frozen=$(grep -hoP '^- 任務：\K.*' "$ROOT"/docs/releases/v$ver-rc.*.md | grep -oP "$TASK_RE" | sort -u)
  allow=$(plan_field 納入 | grep -oP "$TASK_RE")
  fexcl=$( { git -C $ROOT log --full-history "$lastfinal..main" --no-merges --format='%s' -- "${CODE[@]}" | grep -oP "$TASK_RE"; } | sort -u \
           | grep -vxF -f <(printf '%s\n' $frozen $allow $excl ZZZ-0) \
           | grep -xF -f <(grep -oP '^\|\s*\K[A-Z]+-[0-9]+[a-z]?(?=\s*\|)' "$BACKLOG" | sort -u) | tr '\n' ' ')
  excl=$(printf '%s\n' $excl $fexcl | sort -u | tr '\n' ' ')
fi
n=$(git -C $ROOT tag -l "v$ver-rc.*" | sed -E 's/.*-rc\.//' | sort -n | tail -1); rc=$ver-rc.$(( ${n:-0} + 1 ))
B=release/v$ver; WT=$ROOT-wt/release-v$ver
[ "${1:-}" = --dry-check ] && { echo "RELEASE WOULD-RUN v$rc main $M"; exit 0; }   # 推進器用：只判斷要不要出版
: > "$OUT"

# 任務清單：上一個正式版之後 main 上程式碼 commit 標題的 Task ID（限 backlog 有的），加上上一版排除、這版不再排除的任務（審查 P1-1）
prev_excl=$(plan_field 排除 "$ROOT/docs/releases/$lastfinal-plan.md" | grep -oP "$TASK_RE"; f=$(ls -v "$ROOT"/docs/releases/$lastfinal-rc.*.md 2>/dev/null | tail -1); [ -n "$f" ] && grep -oP '^- 凍結排除：\K.*' "$f" | grep -oP "$TASK_RE")
ids=$( { git -C $ROOT log --full-history "$lastfinal..main" --no-merges --format='%s' -- "${CODE[@]}" | grep -oP "$TASK_RE"; printf '%s\n' $prev_excl; } | sort -u \
       | grep -vxF -f <(printf '%s\n' $excl ZZZ-0) | grep -xF -f <(grep -oP '^\|\s*\K[A-Z]+-[0-9]+[a-z]?(?=\s*\|)' "$BACKLOG" | sort -u) | paste -sd' ')
say "出版 v$rc：main $M，版號來源 $src，排除：${excl:-無}${fexcl:+（其中凍結排除：$fexcl）}"

fail() { # reason
  echo "$CT" >> "$COORD/.release-failed"
  local f=$HANDOFF_DIR/RELEASE-fail-v$rc-triage.md
  { echo "**Task ID:** RELEASE-v$rc（卡出版）"
    echo "**From:** release.sh（自動）"
    echo "**To:** triage（出版阻斷優先，TRIAGE-procedure.md 步驟 0）"
    echo "**Background:** 出版 v$rc（main $M，release 分支 $B）失敗：$1。部署未變動（仍為 $(jq -r '.semver // .hash' "$HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null)）。本版任務：${ids:-（無）}；排除：${excl:-無}。"
    echo "**Scope:** 派 swe 從 main 開分支修正，經 platform 批次合入 main 後推進器自動重新出版；或請 PM 在 $PLAN 的「**排除：**」列出肇事任務，先出其餘部分。release 分支由 release.sh 管理，不要在上面改。"
    echo "**Evidence（$OUT 最後 40 行）：**"; echo '```'; tail -40 "$OUT"; echo '```'
    echo "**Notes:** 不要載入任何 skill；triage 不自己改程式碼。"; echo; echo "## Reply"; } > "$f"
  command herdr agent prompt "${RESIDENT[triage]}" "請執行 $f（出版 v$rc 失敗：$1；卡出版，優先處理）" >/dev/null 2>&1
  log release "FAIL v$rc：$1 → $f"; echo "RELEASE FAIL $1"; exit 1
}

git -C $ROOT rev-parse -q --verify "refs/tags/v$ver" >/dev/null && fail "v$ver 已是正式版（計畫檔版號過期，請 PM 更新 $PLAN）"
[ "$(printf '%s\n%s\n' "${lastfinal#v}" "$ver" | sort -V | tail -1)" = "$ver" ] || fail "v$ver 不大於最新正式版 $lastfinal（請 PM 更新 $PLAN）"

# release 分支：每次從 main 重切（分支與 worktree 由本腳本專管）
git -C $ROOT worktree remove --force "$WT" >/dev/null 2>&1; git -C $ROOT branch -D "$B" >/dev/null 2>&1
git -C $ROOT worktree add -b "$B" "$WT" main >>"$OUT" 2>&1 || fail "無法建立 $B worktree"
for x in $excl; do   # 任務合入 main 的方式是批次分支裡的「Merge branch '<TaskID>-…'」，revert 那些 merge（新到舊）
  # 上一個正式版之後的合併，加上「已在上一版但當時被排除（revert）」的合併（審查 P1-1：排除要能跨版延續）
  cs=$(git -C "$WT" log --merges --format=%H --grep "^Merge branch '$x-" "$lastfinal..HEAD"
       git -C "$WT" log --merges --format=%H --grep "^Merge branch '$x-" --since=90.days "$lastfinal" | while read -r c; do
         git -C $ROOT log --format=%H --grep "This reverts commit $c" "$lastfinal" | grep -q . && echo "$c"; done)
  [ -n "$cs" ] || { say "排除 $x：找不到它尚未出版的合併，略過"; continue; }
  for c in $cs; do git -C "$WT" revert --no-edit -m 1 "$c" >>"$OUT" 2>&1 || { git -C "$WT" revert --abort >/dev/null 2>&1; fail "排除 $x 時 revert ${c:0:7} 衝突（後來的任務依賴它）"; }; done
  say "排除 $x（revert $(wc -w <<<"$cs") 個合併）"
done
R=$(git -C "$WT" rev-parse --short HEAD)

say "cargo build --workspace（$B @ $R）"
export CARGO_TARGET_DIR=$ROOT/target-release
( cd "$WT/$RS" && timeout 1800 cargo build --workspace ) </dev/null >>"$OUT" 2>&1 || fail "cargo build 失敗"
say "cargo test --workspace --no-fail-fast"
( cd "$WT/$RS" && timeout 2400 cargo test --workspace --no-fail-fast ) </dev/null >>"$OUT" 2>&1 \
  || fail "cargo test 失敗（$(grep -oP '^test \K\S+(?= \.\.\. FAILED$)' "$OUT" | sort -u | head -8 | tr '\n' ' ')）"
summary=$(grep -oP '^test result: \w+\. \K\d+ passed; \d+ failed; \d+ ignored' "$OUT" | awk '{p+=$1; f+=$3; i+=$5} END {printf "passed=%d,failed=%d,ignored=%d", p, f, i}')

say "deploy-ommd.sh（$B @ $R → v$rc）"
DEPLOY_REF=$(git -C "$WT" rev-parse HEAD) SEMVER_SET=$rc bash $ROOT/scripts/deploy-ommd.sh ${ids:-RELEASE-v$rc} >>"$OUT" 2>&1
dl=$(tail -1 "$OUT")
if [[ "$dl" != "DEPLOY PASS"* ]]; then
  bash $ROOT/scripts/deploy-ommd.sh --rollback >>"$OUT" 2>&1
  fail "部署失敗：$dl（已自動 --rollback：$(tail -1 "$OUT")）"
fi
git -C $ROOT worktree remove --force "$WT" >/dev/null 2>&1   # 分支保留（tag v$rc 指向它）

rep=docs/releases/v$rc.md; mkdir -p "$ROOT/docs/releases"
{ echo "# 出版 v$rc（候選版，$(date '+%F %T')）"; echo
  echo "- release 分支：$B @ $R（從 main $M 切出）；版號來源：$src"
  echo "- 任務：${ids:-無}"; echo "- 排除：${excl:-無}"
  [ -n "$fexcl" ] && echo "- 凍結排除：${fexcl% }（本版已有 rc 後才合入的新功能，自動延到下一版）"
  echo "- cargo build／test --workspace --no-fail-fast：PASS（$summary）"
  echo "- 部署：$dl；tag v$rc。每天一次，回歸沒有新失敗且本版任務都已驗收判定後，在同一 commit 打 v$ver（正式版，對外；release.sh --promote）"; echo
  echo "## 本版程式碼 commit（$lastfinal..$B）"; echo '```'; git -C $ROOT log --no-merges --format='%h %s' "$lastfinal..$B" -- "${CODE[@]}"; echo '```'; } > "$ROOT/$rep"
git -C $ROOT add -- "$rep" && git -C $ROOT commit -q -m "release: v$rc（$B @ $R）PASS（${ids:-無任務}）" -- "$rep" || say "（出版報告 commit 失敗，部署已完成）"

setsid bash $ROOT/scripts/push-remote.sh >"$COORD/push-last.log" 2>&1 < /dev/null 9>&- &
command herdr agent prompt "${RESIDENT[lead]}" "出版 PASS：v$rc（$B @ $R）已部署為候選版。任務：${ids:-無}。請把這些任務在 backlog 標 Deployed（§4.2 C.1），報告 $ROOT/$rep。正式版 v$ver 每天打一次（回歸沒有新失敗、本版任務都已驗收判定；release.sh --promote）。$NS" >/dev/null 2>&1
echo "$CT" >> "$COORD/.release-done"
mkdir -p "$HANDOFF_DIR/archive"; for f in "$HANDOFF_DIR"/RELEASE-fail-v"$ver"-rc.*-triage.md; do [ -f "$f" ] && { printf '\n（release.sh %s：v%s 出版 PASS，本單結案歸檔）\n' "$(date '+%F %T')" "$rc" >> "$f"; mv "$f" "$HANDOFF_DIR/archive/"; }; done   # 審查 C8
log release "PASS v$rc $R，$dl"
echo "RELEASE PASS v$rc $R"
