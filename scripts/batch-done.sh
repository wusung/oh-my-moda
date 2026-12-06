#!/usr/bin/env bash
# platform 批次結束：把通過的批次合入 main（主幹），再觸發出版（release.sh）。
# 2026-12-07 起 develop 退役（使用者：「好，照這個方案改」——main 主幹＋release 分支＋rc／正式版 tag）。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh <batch id>
# 前提：批次 worktree $ROOT-wt/batch-<id> 已合併通過的任務、build＋test＋驗收通過、測試報告／QA 已 commit 到 batch-<id>。
# 檢查：批次切出後 main 的程式碼沒有變（只能有文件 commit），否則批次測過的組合不等於合入後的 main → FAIL，請重建批次。
# 最後一行：BATCH-DONE PASS <main hash> <release 結果> | BATCH-DONE FAIL <原因> | BATCH-DONE WAIT <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
id=${1:?用法：batch-done.sh <batch id>}; B=batch-$id
git -C $ROOT rev-parse -q --verify "$B^{commit}" >/dev/null || { echo "BATCH-DONE FAIL 沒有分支 $B"; exit 1; }
mb=$(git -C $ROOT merge-base main "$B")
git -C $ROOT diff --quiet "$mb" main -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock" \
  || { echo "BATCH-DONE FAIL 批次切出後 main 的程式碼已變動（$(git -C $ROOT log --oneline "$mb..main" -- "$RS/crates" | head -3 | tr '\n' ' ')）：刪除 $B，從最新 main 重建批次再測"; exit 1; }
[ "$(git -C $ROOT rev-list --count "main..$B")" -gt 0 ] || { echo "BATCH-DONE FAIL $B 沒有 main 以外的 commit（沒有任務通過？）"; exit 1; }
# 合入 main：先在批次 worktree 把 main（之後的文件 commit）合入批次分支，再讓 main fast-forward。
#   不在主 tree 做真合併：主 tree 的 index 常有其他角色已 add 未 commit 的檔案，git 遇到這種 index 會拒絕非 ff 合併；ff 則保留它們。
#   main 期間又有新 commit（推進器每 5 分鐘自動提交交接單）→ 重試，最多 5 次。
W=$ROOT-wt/$B; [ -d "$W" ] || { git -C $ROOT worktree add "$W" "$B" >/dev/null 2>&1 || { echo "BATCH-DONE FAIL 無法建立 $W"; exit 1; }; }
ok=""
for try in 1 2 3 4 5; do
  if ! out=$(git -C "$W" merge --no-edit -m "Merge main into $B（合入 main 前同步文件）" main 2>&1); then
    git -C "$W" merge --abort >/dev/null 2>&1
    echo "BATCH-DONE FAIL main 合入 $B 衝突（批次只該改程式碼與測試報告）：$(grep -i conflict <<<"$out" | head -3 | tr '\n' ' ')"; exit 1
  fi
  if out=$(git -C $ROOT merge --ff-only "$B" 2>&1); then ok=1; break; fi
  if grep -q 'would be overwritten' <<<"$out"; then
    log batch "$B 合入 main 被主 tree 未提交改動擋住：$(grep -A3 'would be overwritten' <<<"$out" | sed -n 2,4p | tr '\n' ' ')"
    echo "BATCH-DONE WAIT 主 working tree 有未提交改動擋住合入（$(grep -A3 'would be overwritten' <<<"$out" | sed -n 2,4p | tr '\n' ' ')）；請 lead 清理後重跑本腳本"; exit 1
  fi
  sleep 2   # main 剛被推進（不是 ff）：再同步一次
done
[ -n "$ok" ] || { echo "BATCH-DONE FAIL main 一直在變動，5 次都無法 fast-forward：$(tail -2 <<<"$out" | tr '\n' ' ')"; exit 1; }
m=$(git -C $ROOT rev-parse --short main)
log batch "$B 已合入 main $m → release.sh"
# 出版改背景執行（審查 C14：build＋test 最長約 70 分鐘，超過 platform Bash tool 上限會被整組殺掉）；出版間隔由 lead／PM 在 docs/releases/cadence.md 決定
r=$(bash "$ROOT/scripts/release.sh" --dry-check 2>&1 | tail -1)
[ -n "${BATCH_DONE_SYNC:-}" ] && [[ $r == "RELEASE WOULD-RUN"* ]] && r=$(bash "$ROOT/scripts/release.sh" 2>&1 | tail -1)   # 測試／手動用：同步出版
case "$r" in "RELEASE WOULD-RUN"*) setsid nohup bash "$ROOT/scripts/release.sh" >>"$COORD/release.log" 2>&1 </dev/null & r="出版已背景啟動：${r#RELEASE WOULD-RUN }，結果見 $COORD/release-last.log 最後一行" ;; esac
echo "BATCH-DONE PASS $m（$r）"
