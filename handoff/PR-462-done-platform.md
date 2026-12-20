**Task ID:** PR-462-done（SA-221）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-221 的 PR #462（分支 `SA-221-swe-20261920`，head 69635a5b1d97f0cc2a3a4c1d78d9015c28bcff62）已由腳本以 merge commit 合入 main（3fbdcc12088e6563ccd55b4efee033147c0c77d8），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.13 未滿 120 分鐘（還要 113 分鐘）；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 462 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 3fbdcc12088e6563ccd55b4efee033147c0c77d8^1 69635a5b1d97f0cc2a3a4c1d78d9015c28bcff62) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-221.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-221.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-462-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #462」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-462 SA-221: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-221-swe-20261920`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-221 已經 PR #462 合入 main（3fbdcc12088e），報告 docs/test-reports/SA-221.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50599789777 base=50597468516 known=14`
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-221.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-221.md（追加「## PR #462（Redo）」，含五次衝突退回紀錄）；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md SA-221 段補 /login、/logout、請求路徑優先序、舊憑證庫遷移、無金鑰錯誤提示；commit 6319057e2
- 清理：worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 已移除；分支 SA-221-swe-20261920 已以 -d 刪除（was 69635a5b1）
- 通知：已以 herdr 通知 lead（wD:pT）
**收尾完成：** 2026-12-20 18:11
**Done：** 2026-12-20 18:11
