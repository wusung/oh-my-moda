**Task ID:** PR-387-done（pr/shared-fail-recheck）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 pr/shared-fail-recheck 的 PR #387（分支 `pr/shared-fail-recheck`，head ef1154cb50c8e58a9364ff36f8ced6b22549431b）已由腳本以 merge commit 合入 main（d7a54ee64aed8b6eb9be40e45aa399095a40899c），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 d2545d2 先前出版失敗，等修正；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/pr/shared-fail-recheck-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 387 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base d7a54ee64aed8b6eb9be40e45aa399095a40899c^1 ef1154cb50c8e58a9364ff36f8ced6b22549431b) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/PR-387.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/PR-387.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-387-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #387」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-387 pr/shared-fail-recheck: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/pr-shared-fail-recheck && git -C /home/ubuntu/Workspace/oh-my-moda branch -d pr/shared-fail-recheck`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`pr/shared-fail-recheck 已經 PR #387 合入 main（d7a54ee64aed），報告 docs/test-reports/PR-387.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-19 17:44
**Done：** 2026-12-19 17:44（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）
herdr 通知 lead（wD:pT）已送達（state_change_seq 30332，agent_status done）。不通知 coordinator。
