#!/usr/bin/env bash
# platform 批次結束：把通過的批次經 GitHub PR 合入 main（主幹，scripts/pr-merge.sh），再觸發出版（release.sh）。
# 2026-12-07 起 develop 退役（使用者：「好，照這個方案改」——main 主幹＋release 分支＋rc／正式版 tag）。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh <batch id>
# 前提：批次 worktree $ROOT-wt/batch-<id> 已合併通過的任務、build＋test＋驗收通過、測試報告／QA 已 commit 到 batch-<id>。
# 檢查：批次切出後 main 的程式碼沒有變（只能有文件 commit），否則批次測過的組合不等於合入後的 main → FAIL，請重建批次。
# 已合入（PR 已合併、本機 main 已含批次）時重跑回報 PASS，不重做。同一批次以 flock 序列化（推進器背景執行與手動重跑）。
# 最後一行：BATCH-DONE PASS <main hash> <release 結果> | BATCH-DONE FAIL <原因> | BATCH-DONE WAIT <原因>（等 review、主 tree 未提交改動、另一個執行中）
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-batch.sh"
id=${1:?用法：batch-done.sh <batch id>}; B=batch-$id
git -C $ROOT rev-parse -q --verify "$B^{commit}" >/dev/null || { echo "BATCH-DONE FAIL 沒有分支 $B"; exit 1; }
# 同一批次一次只跑一個（推進器規則 10b 在背景執行、platform 也可能手動重跑）
exec 8>"$(batch_lock_file "$COORD" "$id")"; flock -w 1200 8 || { echo "BATCH-DONE WAIT 批次 $id 有其他腳本執行中（batch-merge／batch-done／batch-abandon；等它結束後再看結果）"; exit 1; }
# 已合入（PR 已合併、本機 main 已含批次）：回報 PASS，不重做；出版由推進器規則 1 處理
if git -C $ROOT merge-base --is-ancestor "$B" main; then
  pr=$(bash "$ROOT/scripts/pr-merge.sh" --status "$B" 2>&1 | tail -1)
  [[ $pr == "PR MERGED"* ]] && { echo "BATCH-DONE PASS $(git -C $ROOT rev-parse --short main)（已合入：${pr#PR MERGED }；出版由推進器規則 1 處理）"; exit 0; }
  echo "BATCH-DONE FAIL $B 已在 main 裡但找不到已合併的 PR（$pr）：請交 triage"; exit 1
fi
mb=$(git -C $ROOT merge-base main "$B")
git -C $ROOT diff --quiet "$mb" main -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock" \
  || { echo "BATCH-DONE FAIL 批次切出後 main 的程式碼已變動（$(git -C $ROOT log --oneline "$mb..main" -- "$RS/crates" | head -3 | tr '\n' ' ')）：刪除 $B，從最新 main 重建批次再測"; exit 1; }
[ "$(git -C $ROOT rev-list --count "main..$B")" -gt 0 ] || { echo "BATCH-DONE FAIL $B 沒有 main 以外的 commit（沒有任務通過？）"; exit 1; }
# 批次分支只能有 batch-merge.sh 的標準合併、batch-done.sh 的 main 同步、只改報告的 commit（2026-12-08 批次 1854：platform 自寫程式碼、
#   手動解衝突、合併訊息不合規）。只在開 PR 前檢查：PR 開出後批次分支不再改，合併後的 GitHub merge commit 也不在檢查範圍
prst=$(bash "$ROOT/scripts/pr-merge.sh" --check "$B" 2>&1 | tail -1)
if [ "$prst" = "PR NONE" ]; then
  bad=$(batch_history_check "$ROOT" "$B" "$(batch_table "$HANDOFF_DIR/BATCH-$id-platform.md" 2>/dev/null | cut -f3 | tr '\n' ' ')" | head -5 | awk 'NR>1{printf "；"} {printf "%s", $0}')
  [ -z "$bad" ] || { echo "BATCH-DONE FAIL $B 不合規：$bad。請以 batch-merge.sh $id 重建批次（合併只由腳本執行，platform 不改程式碼）"; exit 1; }
fi
# 合入 main：
#   ① 批次 worktree 先把 main（之後的文件 commit）合入批次分支 ② pr-merge.sh：推上 GitHub、開 PR，等 review 通過後以 merge commit 合併（WAIT／REJECTED 即停）
#   ③ 批次 worktree fast-forward 到 PR 的 merge commit，再合入本機 main 期間的新 commit ④ 本機 main fast-forward（主 tree 不做真合併：
#   主 tree 的 index 常有其他角色已 add 未 commit 的檔案，git 遇到這種 index 會拒絕非 ff 合併；ff 則保留它們）。
#   本機 main 期間又有新 commit（推進器每 5 分鐘自動提交交接單）→ 重試 ③④，最多 5 次。重跑本腳本時已合併的 PR 直接沿用。
W=$ROOT-wt/$B; [ -d "$W" ] || { git -C $ROOT worktree add "$W" "$B" >/dev/null 2>&1 || { echo "BATCH-DONE FAIL 無法建立 $W"; exit 1; }; }
sync_main() { out=$(OMMD_BATCH_MERGE=1 git -C "$W" merge --no-edit -m "Merge main into $B（合入 main 前同步文件）" main 2>&1) && return 0
  git -C "$W" merge --abort >/dev/null 2>&1
  echo "BATCH-DONE FAIL main 合入 $B 衝突（批次只該改程式碼與測試報告）：$(grep -i conflict <<<"$out" | head -3 | tr '\n' ' ')"; exit 1; }
[ "$prst" = "PR NONE" ] && sync_main   # 已開 PR 就不再改批次分支（review 的是 PR 上的 commit）
pr=$(bash "$ROOT/scripts/pr-merge.sh" "$B" 2>&1 | tail -1)
case "$pr" in
  "PR MERGED"*) ;;
  "PR WAIT"*) echo "BATCH-DONE WAIT ${pr#PR WAIT } 等 review（推進器自動開 review tab 審查）：通過後推進器會在背景重跑本腳本合入，之前不要做後續步驟"; exit 1 ;;
  "PR REJECTED"*) echo "BATCH-DONE FAIL review 不通過（${pr#PR REJECTED }）：退回的任務由推進器交 swe-N／PM 處理並自動撤下本批次；不要做後續步驟"; exit 1 ;;
  *) echo "BATCH-DONE FAIL 經 PR 合入失敗：$pr"; exit 1 ;;   # 持續性／暫時性的處理方式寫在 pr-merge.sh 的原因末尾
esac
read -r _ _ prn M <<<"$pr"
git -C "$W" merge -q --ff-only "$M" 2>/dev/null || { echo "BATCH-DONE FAIL 批次分支無法 fast-forward 到 PR $prn 的 merge commit ${M:0:7}"; exit 1; }
ok=""
for try in 1 2 3 4 5; do
  sync_main
  if out=$(git -C $ROOT merge --ff-only "$B" 2>&1); then ok=1; break; fi
  if grep -q 'would be overwritten' <<<"$out"; then
    log batch "$B（PR $prn 已合入 GitHub main）本機 main 被主 tree 未提交改動擋住：$(grep -A3 'would be overwritten' <<<"$out" | sed -n 2,4p | tr '\n' ' ')"
    echo "BATCH-DONE WAIT PR $prn 已合入 GitHub main，但主 working tree 有未提交改動擋住本機 main 更新（$(grep -A3 'would be overwritten' <<<"$out" | sed -n 2,4p | tr '\n' ' ')）；請 triage 清理後重跑本腳本"; exit 1
  fi
  sleep 2   # main 剛被推進（不是 ff）：再同步一次
done
[ -n "$ok" ] || { echo "BATCH-DONE FAIL main 一直在變動，5 次都無法 fast-forward：$(tail -2 <<<"$out" | tr '\n' ' ')"; exit 1; }
m=$(git -C $ROOT rev-parse --short main)
log batch "$B 經 PR $prn 已合入 main $m → release.sh"
# 出版改背景執行（審查 C14：build＋test 最長約 70 分鐘，超過 platform Bash tool 上限會被整組殺掉）；出版間隔由 lead／PM 在 docs/releases/cadence.md 決定
r=$(bash "$ROOT/scripts/release.sh" --dry-check 2>&1 | tail -1)
case "$r" in "RELEASE WOULD-RUN"*) if rcc=$(python3 -I "$ROOT/scripts/py/rc_consent.py" check --run-line "$r" --handoff "$HANDOFF_DIR" 2>&1); then   # 書面同意閘門（reference/release.md）：無同意不啟動
  [ -n "${BATCH_DONE_SYNC:-}" ] && r=$(bash "$ROOT/scripts/release.sh" 2>&1 | tail -1) || { setsid nohup bash "$ROOT/scripts/release.sh" >>"$COORD/release.log" 2>&1 </dev/null & r="出版已背景啟動：${r#RELEASE WOULD-RUN }，結果見 $COORD/release-last.log 最後一行"; }   # BATCH_DONE_SYNC＝測試／手動用：同步出版
  else r="出版待同意（$rcc）：未啟動 release.sh（只跑 --dry-check；同意檔齊備後推進器規則 1 啟動）"; fi ;; esac
echo "BATCH-DONE PASS $m（PR $prn；$r）"
