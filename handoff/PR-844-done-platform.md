**Task ID:** PR-844-done（D-220）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-220 的 PR #844（分支 `D-220-swe-20262457`，head b864fec74dbf3b462e126597fd494f4b34eb464b）已由腳本以 merge commit 合入 main（12b7f96392f90156a151ff65287fbfeaca0f7ef9），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 844 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 12b7f96392f90156a151ff65287fbfeaca0f7ef9^1 b864fec74dbf3b462e126597fd494f4b34eb464b) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-220.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-220.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-844-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #844」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-844 D-220: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-220-swe-20262457 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-220-swe-20262457`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-220 已經 PR #844 合入 main（12b7f96392f9），報告 docs/test-reports/D-220.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51899459860 commit=b864fec74dbf3b462e126597fd494f4b34eb464b branch=D-220-swe-20262457
JOB changes success
JOB repeat-d197 skipped
JOB deps success
JOB windows-build success
JOB fmt success
JOB lint success
JOB build-test success
JOB scripts-e2e success
JOB release-bin skipped
BASE 51893966886 failed=0
CI NOREGRESS run=51899459860 base=51893966886 known=0
```
報告 commit f236d9196（docs/test-reports/D-220.md、docs/qa/D-220.md）。worktree 與分支已移除。

**Done：** PR #844 收尾
**收尾完成：** 2026-12-26 13:14:52
