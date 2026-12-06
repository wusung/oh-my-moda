#!/usr/bin/env bash
# 批次整合（2026-12-05 使用者：「多個 dev-N 寫好後，先合到一個 develop WT，build 一個版本，測試成功後合回 upstream，不要分開做」）
# 流程：取 develop 當下的快照 D（swe 之後再合入 develop 不影響本次）→ 在臨時 worktree 把 main 合進 D 得到快照 S
#       → cargo build --workspace → cargo test --workspace → main 合到 S（只測過的 S，不是 develop 的最新頭）
#       → 在 main 寫整合報告 docs/integration/<S>.md → deploy-ommd.sh 部署一次（失敗自動 --rollback）→ PASS 後背景 push-remote.sh（main＋deploy-* tag 推 GitHub）
# 不改 develop worktree（避免與 swe 的 ff 合入互搶 index.lock）。由推進器（pump.sh 規則 1）在背景啟動；也可手動執行。
# 結果：最後一行 INTEGRATE PASS <hash> | INTEGRATE FAIL <原因> | INTEGRATE WAIT <原因> | INTEGRATE SKIP <原因>
#   FAIL（build/test/衝突）：main 不變；寫 handoff/INTEGRATE-fail-<develop hash>.md 通知 lead；同一 develop hash 不重跑。
#   WAIT（主 working tree 擋住合回）：已測過的快照記在 .integrate-tested，下輪直接重試合回、不重測。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec 9>"$COORD/.integrate.lock"; flock -n 9 || { echo "INTEGRATE SKIP 已有整合在跑"; exit 0; }
OUT=$COORD/integrate-last.log; : > "$OUT"
TESTED=$COORD/.integrate-tested        # "<develop hash> <快照 S hash> <摘要>"：已通過 build/test 的快照
say() { echo "== $*"; log integrate "$*"; }
D=$(git -C $ROOT rev-parse --short develop) || { echo "INTEGRATE SKIP 沒有 develop 分支"; exit 0; }
ids=""

notify_lead() { # key msg：同一 key 30 分鐘內只通知一次；fail-／wait-（擋部署）送 triage，其餘（pass）送 lead
  local to=${RESIDENT[lead]}; case "$1" in fail-*|wait-*) to=${RESIDENT[triage]} ;; esac
  local st=$COORD/.integrate-notify-${1//[^A-Za-z0-9_-]/_}
  [ $(( $(date +%s) - $(stat -c %Y "$st" 2>/dev/null || echo 0) )) -lt 1800 ] && return 0
  herdr agent prompt "$to" "$2" >/dev/null 2>&1 && touch "$st"
}
fail() { # reason [handoff 檔名]
  local f=$HANDOFF_DIR/${2:-INTEGRATE-fail-$D.md} state=${3:-main 未變動}
  { echo "**Task ID:** INTEGRATE-$D"
    echo "**From:** integrate.sh（自動）"
    echo "**To:** triage"
    echo "**Background:** develop @ $D 整合失敗：$1。$state。包含的任務：${ids:-（無）}"
    echo "**Scope:** 由 triage 決定修法（決策權同 lead）：派 swe 從 develop 開新分支修正後合入 develop（develop 有新 commit 後推進器自動重跑整合）。develop worktree 只接受 ff 合入，不在裡面 revert／reset。"
    echo "**Evidence（$OUT 最後 40 行）：**"; echo '```'; tail -40 "$OUT"; echo '```'
    echo "**Notes:** 不要載入任何 skill；triage 不自己改程式碼（§8.3）；不用通知 coordinator。"; } > "$f"
  notify_lead "fail-$D" "請執行 $f（develop 整合失敗：$1）"
  log integrate "FAIL $D：$1 → $f"; echo "INTEGRATE FAIL $1"; exit 1
}

[ "$(git -C $ROOT rev-list --count --no-merges main.."$D" -- "$RS/crates")" -gt 0 ] || { echo "INTEGRATE SKIP develop 沒有新的程式碼"; exit 0; }
read -r fD fID _ < <(cat "$COORD/.develop-test-fail" 2>/dev/null || echo "- -")
[ "$fD" = "$D" ] && { echo "INTEGRATE SKIP develop @ $D 在 $fID 的 test／驗收沒過，等修正的批次"; exit 0; }
# 只從改到程式碼的 commit 的標題取 Task ID（--full-history：路徑歷史簡化會略過被 revert 過的合併，2026-12-07 v0.1.3 報告「任務：無」）：文件 commit 會提到 FAIL 退回的任務（BATCH-20261205-2103 誤列 SA-174），內文會引用其他任務（BATCH-20261205-2123 誤列 SA-046）
ids=$(git -C $ROOT log --full-history main.."$D" --no-merges --format='%s' -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock" | grep -oP '\b[A-Z]+-[0-9]+[a-z]?\b' | sort -u \
      | while read -r i; do rg -q "^\|\s*$i\s*\|" "$BACKLOG" && echo "$i"; done | tr '\n' ' '); ids=${ids% }

read -r tD S summary < <(cat "$TESTED" 2>/dev/null || echo "- - -")
if [ "$tD" = "$D" ] && git -C $ROOT cat-file -e "$S^{commit}" 2>/dev/null; then
  say "develop @ $D 已測過（快照 $S），直接重試合回 main"
else
  wt=$ROOT-wt/.integrate-$D
  git -C $ROOT worktree remove --force "$wt" >/dev/null 2>&1
  git -C $ROOT worktree add --detach "$wt" "$D" >/dev/null 2>&1 || fail "無法建立臨時 worktree $wt"
  trap 'git -C $ROOT worktree remove --force "$wt" >/dev/null 2>&1' EXIT
  if ! git -C "$wt" merge --no-edit -q main >>"$OUT" 2>&1; then
    # 以 main 為正本的文件（PM／SA／platform／coordinator 直接在 main 提交）衝突時一律採 main 版本；程式碼等其他衝突照舊 FAIL。
    # 起因：2026-12-06 00:52～08:00 整合連續 4 次因 backlog.md 衝突失敗（develop 端的 backlog 改動只來自先前「合入 main」的衝突解決）。
    cf=$(git -C "$wt" diff --name-only --diff-filter=U)
    other=$(grep -vE "^($RS/docs/requirements/|$RS/docs/changelog\.md$|docs/changelog\.md$|docs/usage\.md$|$RS/docs/usage\.md$|handoff/|docs/coordination/|docs/batches/|docs/bootstrap/|docs/qa/|docs/test-reports/|$RS/docs/qa/|$RS/docs/test-reports/)" <<<"$cf")   # 2026-12-06 ec1a4f2：docs/qa、test-reports 的 add/add 衝突也採 main
    if [ -n "$cf" ] && [ -z "$other" ]; then
      while read -r f; do
        if git -C "$wt" cat-file -e "MERGE_HEAD:$f" 2>/dev/null; then git -C "$wt" checkout --theirs -- "$f" && git -C "$wt" add -- "$f"
        else git -C "$wt" rm -q -- "$f"; fi
      done <<<"$cf"
      git -C "$wt" commit --no-edit -q >>"$OUT" 2>&1 || fail "main 合入 develop 快照時衝突（文件衝突採 main 版本後仍無法提交）"
      say "main 合入 develop 快照：文件衝突採 main 版本（$(tr '\n' ' ' <<<"$cf")）"
    else
      fail "main 合入 develop 快照時衝突${other:+（非文件：$(tr '\n' ' ' <<<"$other")）}"
    fi
  fi
  # 沒衝突也一樣：以 main 為正本的流程文件，develop 端的舊版不得蓋掉 main（2026-12-06 12:20 d998c9c 批次合入 D-023 分支，
  # 把 handoff/OMMD-WATCH-monitor.md 還原成舊版，「閒置處理」整節消失 7 小時沒人發現）。只還原 main 有、快照被改或刪的檔；新增檔保留。
  rv=$(git -C "$wt" diff --name-only --diff-filter=MD main HEAD -- handoff/ docs/coordination/ docs/batches/ docs/bootstrap/ "$RS/docs/requirements/" 2>/dev/null)
  if [ -n "$rv" ]; then
    while read -r f; do git -C "$wt" checkout main -- "$f"; done <<<"$rv"
    git -C "$wt" commit -q -m "integrate: 流程文件採 main 版本（$(wc -l <<<"$rv") 檔）" >>"$OUT" 2>&1 || fail "流程文件採 main 版本後無法提交"
    say "流程文件採 main 版本：$(tr '\n' ' ' <<<"$rv")"
  fi
  S=$(git -C "$wt" rev-parse --short HEAD)
  say "整合 develop @ $D → 快照 $S（任務：${ids:-無}）"
  read -r bD bID _ < <(cat "$COORD/.batch-tested" 2>/dev/null || echo "- -")
  # 部署前一律自己重跑 build＋test，不採信批次的「已測」標記（使用者 2026-12-06：「改 integrate.sh 部署前重跑 cargo test」；
  # 起因：BATCH-20261206-1301 測試沒過，platform 卻提交「全部 PASS」的報告，35de844 未經獨立測試即部署）。
  claim=""; [ "$bD" = "$D" ] && claim="（$bID 宣稱 develop @ $D 已測通過）"
  export CARGO_TARGET_DIR=$ROOT/target-integrate
  cd "$wt/$RS" || fail "找不到 $wt/$RS"
  say "cargo build --workspace"
  timeout 1800 cargo build --workspace </dev/null >>"$OUT" 2>&1 || fail "cargo build 失敗$claim"
  say "cargo test --workspace"
  timeout 2400 cargo test --workspace --no-fail-fast </dev/null >>"$OUT" 2>&1 || fail "cargo test 失敗（$(grep -oP '^test \K\S+(?= \.\.\. FAILED$)' "$OUT" | sort -u | head -8 | tr '\n' ' ')）$claim"   # --no-fail-fast：2026-12-07 agent crate 失敗即停，CLI 的 7 個失敗被遮住
  summary=$(grep -E '^test result:' "$OUT" | awk '{p+=$4; f+=$6; i+=$8} END {printf "passed=%d,failed=%d,ignored=%d", p, f, i}')
  cd $ROOT
  # 臨時 worktree 移除後快照 commit 仍須可達：用 ref 保住
  git -C $ROOT update-ref "refs/integrate/$S" "$S"
  echo "$D $S $summary" > "$TESTED"
fi

# 合回 main：main 若在測試期間又有 commit，只允許非程式碼變更（否則需重測）
pre_main=$(git -C $ROOT rev-parse main)
git -C $ROOT log -1 --format=%h "$S"..main -- "$RS/crates" | grep -q . && { rm -f "$TESTED"; fail "main 出現快照之外的程式碼 commit（main 只能由整合流程更新），需重測"; }
if ! git -C $ROOT merge --ff-only -q "$S" >>"$OUT" 2>&1 && ! git -C $ROOT merge --no-edit -q "$S" >>"$OUT" 2>&1; then
  git -C $ROOT merge --abort >/dev/null 2>&1
  blk=$(git -C $ROOT status --short -- "$RS/crates" | awk '{print $2}' | head -5 | tr '\n' ' ')
  notify_lead "wait-$D" "推進器：develop @ $D 已通過 build/test（快照 $S），但合回 main 被主 working tree 的未提交改動擋住：${blk:-見 $OUT}。請依推進器規則 8 把這些改動搬回對應 swe 的 worktree；清乾淨後推進器會自動重試合回（不重測）。$NS"
  log integrate "WAIT $D：合回 main 被主 tree 擋住（$blk）"
  echo "INTEGRATE WAIT 主 working tree 有未提交改動擋住合回 main"; exit 2
fi
m=$(git -C $ROOT rev-parse --short main); rm -f "$TESTED"; git -C $ROOT update-ref -d "refs/integrate/$S" 2>/dev/null
say "main → $m"

rep=docs/integration/$S.md; mkdir -p "$RSDIR/docs/integration"
{ echo "# 整合報告：develop @ $D → 快照 $S（$(date '+%F %T')）"; echo
  echo "- 任務：${ids:-無}"; echo "- cargo build／test --workspace：PASS（$summary）"; echo "- main：$m"; echo
  echo "## 本次合回 main 的程式碼 commit"; echo '```'; git -C $ROOT log --no-merges --format='%h %s' "$pre_main..$m" -- "$RS/crates"; echo '```'; } > "$RSDIR/$rep"
git -C $ROOT add -- "$RS/$rep" && git -C $ROOT commit -q -m "integration: develop @ $D PASS（$ids）" -- "$RS/$rep" || echo "（整合報告 commit 失敗，合回已完成）"

say "deploy-ommd.sh ${ids:-INTEGRATE-$m}"
bash $ROOT/scripts/deploy-ommd.sh ${ids:-INTEGRATE-$m} >>"$OUT" 2>&1
last=$(tail -1 "$OUT")
if [[ "$last" != "DEPLOY PASS"* ]]; then
  bash $ROOT/scripts/deploy-ommd.sh --rollback >>"$OUT" 2>&1
  fail "部署失敗：$last（已自動 --rollback：$(tail -1 "$OUT")）" "INTEGRATE-$m-deploy-fail.md" "main 已合回 $m（程式碼已通過測試，只有部署失敗）"
fi

# 部署 PASS 後把 main＋deploy-* tag 推上 GitHub（使用者 2026-12-06 同意；gitleaks 掃描、不 force，失敗只通知 lead，不影響本次整合結果）
setsid bash $ROOT/scripts/push-remote.sh >"$COORD/push-last.log" 2>&1 < /dev/null &

notify_lead "pass-$m" "整合 PASS：develop @ $D（$summary）已合回 main $m 並部署。任務：${ids:-無}。請把這些任務在 backlog 標 Deployed（§4.2 C.1），報告 $RSDIR/$rep。本批若含自舉相關（BOOT-*、PARITY P0）改動，請執行 bash $ROOT/scripts/qa-start.sh 重開 qa 做自舉測試（測完自動關 tab）。"
log integrate "PASS $D → main $m，$last"
echo "INTEGRATE PASS $m"
