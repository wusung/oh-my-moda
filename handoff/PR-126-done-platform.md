**Task ID:** PR-126-done（MAIN-DIRECT-9fdbd92-fix）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-DIRECT-9fdbd92-fix 的 PR #126（分支 `MAIN-DIRECT-9fdbd92-fix-swe-20261326`，head 82610ff02221d5b464bf6e5b3a55f0189555b452）已由腳本以 merge commit 合入 main（0aa8b64e8dbb2c53aea6262ad0288e94e0203175），本機 main 已同步。出版：RELEASE SKIP v0.6.0 沒有新的相關變動；v0.7.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.7.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9fdbd92-fix-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 126 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 0aa8b64e8dbb2c53aea6262ad0288e94e0203175^1 82610ff02221d5b464bf6e5b3a55f0189555b452) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-DIRECT-9fdbd92-fix.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-DIRECT-9fdbd92-fix.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-126-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #126」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-126 MAIN-DIRECT-9fdbd92-fix: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-DIRECT-9fdbd92-fix-swe-20261326 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-DIRECT-9fdbd92-fix-swe-20261326`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-DIRECT-9fdbd92-fix 已經 PR #126 合入 main（0aa8b64e8dbb），報告 docs/test-reports/MAIN-DIRECT-9fdbd92-fix.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**Done:** PR-126 (MAIN-DIRECT-9fdbd92-fix) 已全面收尾：(1) CI NOREGRESS run=49214052435 base=49212380314 known=1（BASE failed=1 boot3_hooks::a4_real_git_guard_blocks_git_stash，本次 FIXED）；(2) 寫入 docs/test-reports/MAIN-DIRECT-9fdbd92-fix.md 與 docs/qa/MAIN-DIRECT-9fdbd92-fix.md（CI run id、build/test 判定、BASEFAIL/FIXED 行、CI Output 區塊、Review PASS、Merge-guard Passed）；(3) 無使用者入口功能（僅修 CI fixture 寫法），未追加 usage.md 教學；(4) commit 6ae92893（pathspec 僅提交兩份報告）；(5) worktree /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-DIRECT-9fdbd92-fix-swe-20261326 已移除、分支 MAIN-DIRECT-9fdbd92-fix-swe-20261326 已刪除；(6) herdr 通知 lead（wD:pT）已完成（exit code 0），不通知 coordinator。**收尾完成：** 2026-12-14 13:51