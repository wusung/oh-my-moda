**Task ID:** PR-717-done（D-209）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-209 的 PR #717（分支 `D-209-swe-20262327`，head 14fc32d23e003629e391e09b17bee59553a43c2c）已由腳本以 merge commit 合入 main（236a6cbde682ce64e9dd04fa0f3ed8b86144509a），本機 main 已同步。出版：RELEASE SKIP v0.10.0 沒有新的相關變動；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-209-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 717 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 236a6cbde682ce64e9dd04fa0f3ed8b86144509a^1 14fc32d23e003629e391e09b17bee59553a43c2c) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-209.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-209.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-717-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #717」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-717 D-209: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-209-swe-20262327 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-209-swe-20262327`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-209 已經 PR #717 合入 main（236a6cbde682），報告 docs/test-reports/D-209.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51292082461 commit=14fc32d23e003629e391e09b17bee59553a43c2c branch=D-209-swe-20262327
JOB changes success
JOB scripts-e2e success
JOB build-test success
JOB deps success
JOB fmt success
JOB windows-build success
JOB lint success
JOB release-bin skipped
BASE 51287502184 failed=0
CI NOREGRESS run=51292082461 base=51287502184 known=0
```
報告 commit 100255925（docs/test-reports/D-209.md、docs/qa/D-209.md）。worktree 與分支已移除。

**Done：** PR #717 收尾
**收尾完成：** 2026-12-23 17:06:17
