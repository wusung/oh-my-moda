**Task ID:** PR-502-done（SA-043）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-043 的 PR #502（分支 `SA-043-swe-20261981`，head 312136efc2bfd6b3a047f73bea6ad660602c22a2）已由腳本以 merge commit 合入 main（75567f217f79d2054b2d2dcce8b5c4aba7d313f1），本機 main 已同步。出版：RELEASE SKIP v0.8.0 同一狀態 2408690 先前出版失敗，等修正；v0.9.0 距 v0.9.0-rc.3 未滿 120 分鐘（還要 116 分鐘）；新版號 v0.10.0 距上一次新開版號 v0.9.0-rc.1 未滿 120 分鐘（還要 30 分鐘）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 502 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 75567f217f79d2054b2d2dcce8b5c4aba7d313f1^1 312136efc2bfd6b3a047f73bea6ad660602c22a2) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-043.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-043.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-502-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #502」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-502 SA-043: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-swe-20261981 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-043-swe-20261981`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-043 已經 PR #502 合入 main（75567f217f79），報告 docs/test-reports/SA-043.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50615446066 base=50609939812 known=18`
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-043.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-043.md（追加「## PR #502（Redo）」，含 4 次衝突＋1 次 CI FAIL 退回）；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 新增「-p 權限提示由誰回答：--permission-prompts host／none 與 --permission-prompt-tool（SA-043 / REQ-043）」段；commit 6f71db8e0
- 清理：worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-swe-20261981 已移除；分支 SA-043-swe-20261981 已以 -d 刪除
- 通知：已以 herdr 通知 lead（wD:pT）
**收尾完成：** 2026-12-20 20:09
**Done：** 2026-12-20 20:09
