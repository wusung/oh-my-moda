**Task ID:** PR-501-done（D-066）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-066 的 PR #501（分支 `D-066-swe-20261982`，head d649008b9f0e9ac9e5ccd6737c0ec59ab909bc06）已由腳本以 merge commit 合入 main（8d774d4c7b8d1288c559fc11ad0c1751f4cadfb4），本機 main 已同步。出版：RELEASE SKIP v0.8.0 沒有新的相關變動；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-066-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 501 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 8d774d4c7b8d1288c559fc11ad0c1751f4cadfb4^1 d649008b9f0e9ac9e5ccd6737c0ec59ab909bc06) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-066.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-066.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-501-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #501」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-501 D-066: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20261982 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-066-swe-20261982`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-066 已經 PR #501 合入 main（8d774d4c7b8d），報告 docs/test-reports/D-066.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50588993929 base=50586163159 known=0`；全部 job success。
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-066.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/D-066.md（新建，含 CI lint FAIL run 50588028633 退回紀錄）；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 新增「### acceptEdits 只自動放行工作目錄內的編輯（D-066）」（commit 54cd4b592）。
- 清理：worktree 已移除；`Deleted branch D-066-swe-20261982 (was d649008b9)`。
- lead（wD:pT）已通知。
**收尾完成：** 2026-12-20 15:58
**Done：** 2026-12-20 15:58
