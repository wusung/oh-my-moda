**Task ID:** PR-384-done（pr/audit-merged-dispatch-done）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 pr/audit-merged-dispatch-done 的 PR #384（分支 `pr/audit-merged-dispatch-done`，head 52e92aa56a336d49c79700d4079fc348acc2b7a6）已由腳本以 merge commit 合入 main（958390b48fd66784c96de83b1730c94a6bed4813），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 d2545d2 先前出版失敗，等修正；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/pr-audit-merged-dispatch-done-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 384 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 958390b48fd66784c96de83b1730c94a6bed4813^1 52e92aa56a336d49c79700d4079fc348acc2b7a6) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/PR-384.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/PR-384.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-384-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #384」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-384 pr/audit-merged-dispatch-done: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/pr-audit-merged-dispatch-done && git -C /home/ubuntu/Workspace/oh-my-moda branch -d pr/audit-merged-dispatch-done`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`pr/audit-merged-dispatch-done 已經 PR #384 合入 main（958390b48fd6），報告 docs/test-reports/PR-384.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-19 17:30
**Done：** 2026-12-19 17:30（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）
herdr 通知 lead（wD:pT）已送達（state_change_seq 30301，agent_status done）。不通知 coordinator。
