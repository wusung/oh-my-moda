**Task ID:** PR-732-done（SA-217）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-217 的 PR #732（分支 `SA-217-swe-20262344`，head c126810460a64993b26ac5c8ff328539b5062082）已由腳本以 merge commit 合入 main（ed4abfea90674e115ac827ca81856d254ec3a719），本機 main 已同步。出版：RELEASE SKIP 出版暫停中（/home/ubuntu/.local/state/oh-my-moda/release/hold：第六批 #732（SA-217）合入窗口；coordinator 2026-12-23 21:33:14；handoff/RELEASE-hold-merge-window-coordinator.md）。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 732 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base ed4abfea90674e115ac827ca81856d254ec3a719^1 c126810460a64993b26ac5c8ff328539b5062082) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-217.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-217.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-732-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #732」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-732 SA-217: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20262344 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-217-swe-20262344`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-217 已經 PR #732 合入 main（ed4abfea9067），報告 docs/test-reports/SA-217.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51340874953 commit=c126810460a64993b26ac5c8ff328539b5062082 branch=SA-217-swe-20262344
JOB changes success
JOB deps success
JOB scripts-e2e success
JOB fmt success
JOB build-test success
JOB lint success
JOB windows-build success
JOB release-bin skipped
BASE 51329182788 failed=0
CI NOREGRESS run=51340874953 base=51329182788 known=0
```
報告 commit e1ceb3801（docs/test-reports/SA-217.md、docs/qa/SA-217.md）。worktree 與分支已移除。

**Done：** PR #732 收尾
**收尾完成：** 2026-12-23 21:35:40
