**Task ID:** PR-563-done（SA-252）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-252 的 PR #563（分支 `SA-252-swe-20262131`，head 6bb976b76a124938f011579884742988b33fb574）已由腳本以 merge commit 合入 main（ff7ad12b547f6aaf9b15e57ebc85342a5f70cc1a），本機 main 已同步。出版：出版已背景啟動：v0.9.0-rc.5 main ce72d0edc，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 563 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base ff7ad12b547f6aaf9b15e57ebc85342a5f70cc1a^1 6bb976b76a124938f011579884742988b33fb574) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-252.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-252.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-563-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #563」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-563 SA-252: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-252-swe-20262131`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-252 已經 PR #563 合入 main（ff7ad12b547f），報告 docs/test-reports/SA-252.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：2026-12-21 15:24:01**