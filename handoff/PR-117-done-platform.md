**Task ID:** PR-117-done（SA-217）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-217 的 PR #117（分支 `SA-217-swe-20261315`，head 69f3bad888b6a829263ac47b4df527a08c16cb6b）已由腳本以 merge commit 合入 main（8460aa6d776707c8304b441d6bc9786a102cf4d7），本機 main 已同步。出版：RELEASE SKIP v0.6.0 沒有新的相關變動；v0.7.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.7.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 117 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 8460aa6d776707c8304b441d6bc9786a102cf4d7^1 69f3bad888b6a829263ac47b4df527a08c16cb6b) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-217.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-217.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-117-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #117」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-117 SA-217: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-217-swe-20261315`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-217 已經 PR #117 合入 main（8460aa6d7767），報告 docs/test-reports/SA-217.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**Done:** PR-117 (SA-217) 已全面收尾：(1) CI NOREGRESS run=49244276311 base=49154438560 known=0；(2) 寫入 docs/test-reports/SA-217.md 與 docs/qa/SA-217.md（CI run id、build/test 判定、BASE failed=0、CI Output 區塊、Review PASS、Merge-guard Passed）；(3) agent-prompt 子命令為進階 CLI 參數，非一般使用者入口，未追加 usage.md 教學；(4) commit 11129f61（pathspec 僅提交兩份報告）；(5) worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315 已移除、分支 SA-217-swe-20261315 已刪除；(6) herdr 通知 lead（wD:pT）已完成（agent_status=done），不通知 coordinator。**收尾完成：** 2026-12-14 17:30