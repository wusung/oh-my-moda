**Task ID:** PR-371-done（MAIN-CI-fail-408b7df52996）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-408b7df52996 的 PR #371（分支 `MAIN-CI-fail-408b7df52996-swe-20261804`，head debc3f2723a8c6de74928e5ae1be5a44add4690c）已由腳本以 merge commit 合入 main（c83ca29729183ddbc0fe6440c672ac3e703fa83c），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 e3ea37c 先前出版失敗，等修正；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-408b7df52996-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 371 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base c83ca29729183ddbc0fe6440c672ac3e703fa83c^1 debc3f2723a8c6de74928e5ae1be5a44add4690c) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-408b7df52996.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-408b7df52996.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-371-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #371」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-371 MAIN-CI-fail-408b7df52996: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-408b7df52996-swe-20261804 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-408b7df52996-swe-20261804`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-408b7df52996 已經 PR #371 合入 main（c83ca2972918），報告 docs/test-reports/MAIN-CI-fail-408b7df52996.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-19 13:04:55
**Done：** 2026-12-19 13:04:55（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）

**稽核確認：** PR-371-done（MAIN-CI-fail-408b7df52996）全部 7 步驟已完成：ci-result NOREGRESS（run 50444903080、build-test SKIPPED docs-only）、docs/test-reports/MAIN-CI-fail-408b7df52996.md 與 docs/qa/MAIN-CI-fail-408b7df52996.md 新建並追加 ## PR #371（純文件，無使用者入口，不動 usage.md）、pathspec commit ed6b7d217、worktree remove + branch -d 成功、herdr 通知 lead wD:pT（已註於 Reply）、Reply 寫收尾完成時間。稽核複查：mtime 已更新，re-check 預期 OK。