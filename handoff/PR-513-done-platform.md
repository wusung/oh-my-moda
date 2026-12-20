**Task ID:** PR-513-done（MAIN-CI-fail-b3edeebdc874）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-b3edeebdc874 的 PR #513（分支 `MAIN-CI-fail-b3edeebdc874-swe-20262007`，head d4996a03df4720d28ac1f0f8f577277976e09122）已由腳本以 merge commit 合入 main（7cd62c69148407d83e2265e41d7818415d7ac66a），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.14 未滿 120 分鐘（還要 105 分鐘）；v0.9.0 沒有新的相關變動；新版號 v0.10.0 距上一次新開版號 v0.9.0-rc.1 未滿 120 分鐘（還要 81 分鐘）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b3edeebdc874-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 513 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 7cd62c69148407d83e2265e41d7818415d7ac66a^1 d4996a03df4720d28ac1f0f8f577277976e09122) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-b3edeebdc874.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-b3edeebdc874.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-513-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #513」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-513 MAIN-CI-fail-b3edeebdc874: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-b3edeebdc874-swe-20262007`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-b3edeebdc874 已經 PR #513 合入 main（7cd62c691484），報告 docs/test-reports/MAIN-CI-fail-b3edeebdc874.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50607558207 base=50605635429 known=18`（13 個 FIXED；剩 d060_max_tokens 5 個屬 D-060 PR #514）
- 報告：新建 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-b3edeebdc874.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-b3edeebdc874.md；只改測試、無使用者入口，未改 usage；commit 0790720eb
- 清理：worktree /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007 已移除；分支 MAIN-CI-fail-b3edeebdc874-swe-20262007 已以 -d 刪除
- 通知：已以 herdr 通知 lead（wD:pT）
**收尾完成：** 2026-12-20 19:51
**Done：** 2026-12-20 19:51
