**Task ID:** PR-495-done（SA-016）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-016 的 PR #495（分支 `SA-016-swe-20261965`，head 1cd1a884b88a089d55f48de4e71d1270fa11ab41）已由腳本以 merge commit 合入 main（515e2fc014711397c2e63fe821a5bb76eb662af8），本機 main 已同步。出版：出版已背景啟動：v0.8.0-rc.11 main a03be1934，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-016-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 495 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 515e2fc014711397c2e63fe821a5bb76eb662af8^1 1cd1a884b88a089d55f48de4e71d1270fa11ab41) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-016.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-016.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-495-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #495」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-495 SA-016: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-20261965 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-016-swe-20261965`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-016 已經 PR #495 合入 main（515e2fc01471），報告 docs/test-reports/SA-016.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50581778866 base=50580264064 known=0`；全部 job success。
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-016.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-016.md 檔尾追加「## PR #495（Redo）」；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md「### 除錯選項（SA-016）」補 filter、--debug-file、/debug（commit a16fc3d9c）。
- 清理：worktree 已移除；`Deleted branch SA-016-swe-20261965 (was 1cd1a884b)`。
- lead（wD:pT）已通知（含 QA 重測提醒）。
**收尾完成：** 2026-12-20 15:26
**Done：** 2026-12-20 15:26
