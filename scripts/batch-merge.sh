#!/usr/bin/env bash
# 批次合併（platform 批次步驟 1、2、5；使用者 2026-12-08：「4 項都做」——合併改腳本，不再由 platform 手動 merge）。
# 起因：批次 20261207-1854 platform 手動合併 14 小時：自寫程式碼 commit、手動解衝突、合併訊息不合規（release.sh 依
#       `Merge branch '<分支>' into batch-<id>` 辨識任務）、同一任務合兩次。
# 用法：batch-merge.sh <batch id> [--exclude <TaskID|分支>…]
#       batch-merge.sh <batch id> --empty（只把批次 worktree 設為 main、記下基準 main，跑基準測試用）
#   依 handoff/BATCH-<id>-platform.md 的任務表格（只認第一個「| Task ID |」表頭的表格），把批次 worktree $ROOT-wt/batch-<id>
#   重設為 main（reset --hard＋clean；不加 -x，保留 target/ 編譯快取；skill reference/guards.md 原 Git Worktree §7 的腳本例外），再逐一：
#     修正分支（DEVELOP-REGRESS-*／REGRESS-*／RELEASE-v*／INTEGRATE-*）先合，其餘依表格順序；同一分支或同一 Task ID 只合一次；
#     merge-guard.sh FAIL → 寫／追加 verify-fail（分類：實作缺陷），跳過；
#     git merge --no-ff --no-edit（標準訊息；OMMD_BATCH_MERGE=1 讓 git hook commit-msg 放行）；
#     衝突 → merge --abort、寫／追加 verify-fail、跳過；分支已在 main（Already up to date）→ SKIP；
#     其他合併錯誤（非衝突）→ 停止，BATCH-MERGE FAIL 交 triage（不寫 verify-fail，避免派 dev-N 修不存在的缺陷）。
#   --exclude：排除的任務（批次驗證 FAIL 後重建時用；verify-fail 由 platform 寫）。已開 PR（review 中）的批次拒絕重建。
#   表格中合併單欄是 task_pr.py 的 PR 紀錄（含 BODY_MARK）的任務一律略過（stderr 印 SKIP；2026-12-10 C3：task PR 由 pr-merge.sh 合併，
#   hold-batch 被刪也不重複合併；過濾在 scripts/py/pr_lib.py batch-skip-taskpr）。
# 輸出：每個任務一行 `MERGED <TaskID> <分支>`／`SKIP <TaskID> <原因>`／`FAIL <TaskID> <原因>`；
#   最後一行 `BATCH-MERGE OK <id> merged=<n> failed=<n> skipped=<n>` 或 `BATCH-MERGE FAIL <原因>`。結果另寫 $COORD/.batch-merge-<id>.txt。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-batch.sh"
id=${1:-}; [[ $id =~ ^[0-9]{8}-[0-9]{4}$ ]] || { echo "BATCH-MERGE FAIL batch id 格式不符：${id:-（空）}"; exit 1; }
shift; excl=" "; empty=""
while [ $# -gt 0 ]; do case "$1" in --exclude) shift; while [ $# -gt 0 ] && [[ $1 != --* ]]; do excl+="$1 "; shift; done ;; --empty) empty=1; shift ;; *) echo "BATCH-MERGE FAIL 未知參數 $1"; exit 1 ;; esac; done
B=batch-$id; W=$ROOT-wt/$B; bf=$HANDOFF_DIR/BATCH-$id-platform.md; out=$COORD/.batch-merge-$id.txt; basef=$COORD/.batch-base-$id
[ -f "$bf" ] || { echo "BATCH-MERGE FAIL 沒有批次單 $bf"; exit 1; }
git -C $ROOT cat-file -e "main:docs/batches/$id.md" 2>/dev/null && { echo "BATCH-MERGE FAIL 批次 $id 已結束（main 有 docs/batches/$id.md）"; exit 1; }
exec 7>"$(batch_lock_file "$COORD" "$id")"; flock -n 7 || { echo "BATCH-MERGE FAIL 批次 $id 有其他腳本執行中（batch-merge／batch-done／batch-abandon）"; exit 1; }
rows=$(batch_table "$bf" | python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" batch-skip-taskpr); [ -n "$rows" ] || { echo "BATCH-MERGE FAIL 批次單沒有任務表格（| Task ID | 合併單 | 分支 | worktree |）"; exit 1; }

# 已開 PR（review 中）的批次不重建
if git -C $ROOT rev-parse -q --verify "refs/heads/$B" >/dev/null; then
  pc=$(bash "$ROOT/scripts/pr-merge.sh" --status "$B" 2>/dev/null | tail -1)
  case "$pc" in
    "PR NONE") ;;
    "PR FAIL"*|"") echo "BATCH-MERGE FAIL 無法確認 $B 是否已開 PR（${pc:-pr-merge.sh 沒有輸出}）：稍後重跑"; exit 1 ;;
    *) echo "BATCH-MERGE FAIL $B 已有 PR（$pc）：review 中不重建；要重來請先撤下（batch-abandon.sh $id --reason \"<原因>\"）"; exit 1 ;;
  esac
fi
# 批次 worktree 重設為 main（保留 target/ 編譯快取）；不存在或不在批次分支上就重建
if [ -d "$W" ] && [ "$(git -C "$W" symbolic-ref --short -q HEAD 2>/dev/null)" = "$B" ]; then
  git -C "$W" merge --abort >/dev/null 2>&1; git -C "$W" cherry-pick --abort >/dev/null 2>&1
  { git -C "$W" reset -q --hard main && git -C "$W" clean -fdq; } || { echo "BATCH-MERGE FAIL 無法把 $W 重設到 main"; exit 1; }   # clean 不加 -x：保留被 ignore 的 target/
else
  [ -d "$W" ] && { git -C $ROOT worktree remove --force "$W" 2>/dev/null || rm -rf -- "${W:?}"; git -C $ROOT worktree prune; }
  git -C $ROOT rev-parse -q --verify "refs/heads/$B" >/dev/null && { git -C $ROOT branch -q -D "$B" || { echo "BATCH-MERGE FAIL 無法刪除舊分支 $B"; exit 1; }; }
  git -C $ROOT worktree add -q -b "$B" "$W" main || { echo "BATCH-MERGE FAIL git worktree add 失敗"; exit 1; }
fi
base=$(git -C "$W" rev-parse HEAD)
if [ -n "$empty" ]; then echo "$base" > "$basef"; echo "BATCH-MERGE OK $id empty（$W 為 main ${base:0:7}，尚未合併；跑完基準測試再執行 batch-merge.sh $id）"; exit 0; fi

vfail() { # <TaskID> <分支> <原因> <細節>：寫或追加 verify-fail（保留既有的暫停、釐清紀錄）
  local f=$HANDOFF_DIR/$1-verify-fail.md
  if [ -f "$f" ]; then
    { echo; echo "## 重驗：批次 $id 合併（batch-merge.sh，$(date '+%F %T')）"; echo; echo "**分類：** 實作缺陷"; echo "- 分支：$2"; echo "- 失敗：$3"; echo; printf '%s\n' "$4" | quote_text; } >> "$f"
  else
    { echo "**Task ID:** $1"; echo "**From:** batch-merge.sh（批次 $id，自動）"; echo "**To:** dev-N（推進器派）"; echo "**分支：** $2"
      echo "**分類：** 實作缺陷"; echo; echo "## 失敗項目"; echo "- $3"; echo; echo "## 真實輸出（工具輸出，以 > 引用）"
      printf '%s\n' "$4" | quote_text
      echo; echo "## 建議修正"
      case "$3" in
        合併衝突*) echo "- 在原分支 \`git merge main\` 解掉衝突，保留 main 既有程式碼；cargo check --workspace 通過後 commit，重交合併單。" ;;
        *) echo "- 依上面 merge-guard 的原因修正（程式碼放在 crates/ 內、不要蓋掉 main 既有程式碼），cargo check --workspace 通過後 commit，重交合併單。" ;;
      esac; } > "$f"
  fi
}
res() { echo "$1" | tee -a "$out"; }

: > "$out"; nm=0; nf=0; ns=0; seenb=" "; seent=" "
while IFS=$'\t' read -r tid mr br; do
  [ -n "$tid" ] || continue
  [[ $tid =~ $BATCH_TID_RE && $tid != *..* ]] || { res "FAIL ${tid:0:40} Task ID 格式不符（表格被改過？），交 triage"; nf=$((nf+1)); continue; }
  if [[ "$excl" == *" $tid "* || "$excl" == *" $br "* ]]; then res "SKIP $tid 排除"; ns=$((ns+1)); continue; fi
  if ! batch_branch_ok "$br" || ! git -C $ROOT rev-parse -q --verify "refs/heads/$br" >/dev/null; then
    res "FAIL $tid 找不到分支或分支名不合法（${br:-空}）：請 lead 查明"; nf=$((nf+1)); continue; fi
  batch_branch_of "$tid" "$br" || { res "FAIL $tid 分支 $br 不屬於此 Task ID（應為 $tid、$tid-… 或出版線修正 RELEASE-v<X.Y.Z>-<slug>；表格被改過？），交 triage"; nf=$((nf+1)); continue; }
  if [[ "$seenb" == *" $br "* || "$seent" == *" $tid "* ]]; then res "SKIP $tid 同一分支或 Task ID 已處理過（表格重複）"; ns=$((ns+1)); continue; fi
  seenb+="$br "; seent+="$tid "
  rmr=$(realpath -m -- "$mr" 2>/dev/null)
  [ "$rmr" = "$HANDOFF_DIR/$tid-merge-platform.md" ] || { res "FAIL $tid 合併單路徑不符（$mr；應為 $HANDOFF_DIR/$tid-merge-platform.md）"; nf=$((nf+1)); continue; }
  g=$(MERGE_DOC=$rmr bash "$ROOT/scripts/merge-guard.sh" "$br" 2>&1); gl=$(tail -1 <<<"$g")
  if [[ $gl != "GUARD PASS"* ]]; then
    vfail "$tid" "$br" "merge-guard：${gl#GUARD FAIL $br }" "$g"; res "FAIL $tid merge-guard：${gl#GUARD FAIL $br }"; nf=$((nf+1)); continue; fi
  before=$(git -C "$W" rev-parse HEAD)
  if mo=$(OMMD_BATCH_MERGE=1 git -C "$W" merge --no-ff --no-edit "$br" 2>&1); then
    if [ "$(git -C "$W" rev-parse HEAD)" = "$before" ]; then res "SKIP $tid 分支 $br 已在 main（沒有新改動）"; ns=$((ns+1))
    else res "MERGED $tid $br"; nm=$((nm+1)); fi
  else
    cf=$(git -C "$W" diff --name-only --diff-filter=U 2>/dev/null | tr '\n' ' ')
    git -C "$W" merge --abort >/dev/null 2>&1 || git -C "$W" reset -q --merge >/dev/null 2>&1
    if [ -z "$cf" ]; then   # 非衝突的失敗（hook 拒絕、未追蹤檔擋住、IO）：不是任務的缺陷
      res "FAIL $tid 合併失敗（非衝突）：$(tail -2 <<<"$mo" | tr '\n' ' ' | cut -c1-200)"
      res "BATCH-MERGE FAIL $tid 合併失敗（非衝突），已停止：交 triage（$HANDOFF_DIR/BATCH-$id-merge-fail-triage.md 附本輸出）"; exit 1
    fi
    vfail "$tid" "$br" "合併衝突：$cf" "$mo"; res "FAIL $tid 合併衝突：$cf"; nf=$((nf+1))
  fi
done < <(awk -F'\t' -v re="$BATCH_FIX_RE" '{print ($3 ~ re ? 0 : 1) "\t" NR "\t" $0}' <<<"$rows" | sort -t$'\t' -k1,1n -k2,2n | cut -f3-)
[ -z "$(git -C "$W" status --porcelain --untracked-files=no)" ] || { echo "BATCH-MERGE FAIL 合併後 worktree 不乾淨：$(git -C "$W" status --short | head -3 | tr '\n' ' ')"; exit 1; }
[ -f "$basef" ] && [ "$(cat "$basef")" != "$base" ] && res "WARN 基準測試時的 main $(cut -c1-7 "$basef") 已變為 ${base:0:7}：請重跑步驟 1 的基準測試（batch-merge.sh $id --empty）"
log batch "$B batch-merge：合併 $nm、失敗 $nf、略過 $ns"
res "BATCH-MERGE OK $id merged=$nm failed=$nf skipped=$ns"
