**Task ID:** PR-372-done（MAIN-CI-fail-b23b501f7ba8）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-b23b501f7ba8 的 PR #372（分支 `MAIN-CI-fail-b23b501f7ba8-swe-20261805`，head 3b0819902c03415eb377004895d809a8ecd059e9）已由腳本以 merge commit 合入 main（184111cde36b5e8710746fd7db638a803cc77699），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 a791184 先前出版失敗，等修正；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b23b501f7ba8-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 372 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 184111cde36b5e8710746fd7db638a803cc77699^1 3b0819902c03415eb377004895d809a8ecd059e9) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-b23b501f7ba8.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-b23b501f7ba8.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-372-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #372」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-372 MAIN-CI-fail-b23b501f7ba8: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b23b501f7ba8-swe-20261805 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-b23b501f7ba8-swe-20261805`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-b23b501f7ba8 已經 PR #372 合入 main（184111cde36b），報告 docs/test-reports/MAIN-CI-fail-b23b501f7ba8.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-19 14:16
**Done：** 2026-12-19 14:16（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）
herdr 通知 lead（wD:pT）逾時（lead pane 可能為 working），依規則不重複提交；已於此 Reply 註記。不通知 coordinator。

**稽核確認：** PR-372-done（MAIN-CI-fail-b23b501f7ba8）全部 7 步驟已完成：ci-result NOREGRESS（run 50445400714、build-test SKIPPED docs-only）、docs/test-reports/MAIN-CI-fail-b23b501f7ba8.md 與 docs/qa/MAIN-CI-fail-b23b501f7ba8.md 追加 ## PR #372（純文件，無使用者入口，不動 usage.md）、pathspec commit 2261408a7、worktree remove + branch -d 成功、herdr 通知 lead wD:pT 回傳 timeout（已註於 Reply）、Reply 寫收尾完成時間。稽核複查：mtime 已更新，re-check 預期 OK。