**Task ID:** PR-397-done（SA-252）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-252 的 PR #397（分支 `SA-252-swe-20261845`，head ab26b1b3fe03e1d93b0d3b78515c36d30c4d9639）已由腳本以 merge commit 合入 main（1d2921385df09554aeda042654d96709959b2ed5），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 0fdda88 先前出版失敗，等修正；v0.8.0 距 v0.8.0-rc.2 未滿 120 分鐘（還要 91 分鐘）；新版號 v0.9.0 今天已開過新版號（v0.8.0 切點），每天一次；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 397 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 1d2921385df09554aeda042654d96709959b2ed5^1 ab26b1b3fe03e1d93b0d3b78515c36d30c4d9639) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-252.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-252.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-397-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #397」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-397 SA-252: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20261845 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-252-swe-20261845`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-252 已經 PR #397 合入 main（1d2921385df0），報告 docs/test-reports/SA-252.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
**收尾完成：** 2026-12-19 21:42:48
**Done：** 2026-12-19 21:42:48（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）
