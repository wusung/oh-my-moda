**Task ID:** PR-800-done（D-283-arrow-keys）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-283-arrow-keys 的 PR #800（分支 `D-283-arrow-keys-swe-20262403`，head a3f4a0b994dce30de3c74dd7389d8aa69d0ad0a8）已由腳本以 merge commit 合入 main（3a5bb9e72f60db2a6c0557cee517978312ca33c8），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-283-arrow-keys-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 800 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 3a5bb9e72f60db2a6c0557cee517978312ca33c8^1 a3f4a0b994dce30de3c74dd7389d8aa69d0ad0a8) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-283-arrow-keys.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-283-arrow-keys.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-800-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #800」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-800 D-283-arrow-keys: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-283-arrow-keys-swe-20262403`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-283-arrow-keys 已經 PR #800 合入 main（3a5bb9e72f60），報告 docs/test-reports/D-283-arrow-keys.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51825242278 commit=a3f4a0b994dce30de3c74dd7389d8aa69d0ad0a8 branch=D-283-arrow-keys-swe-20262403
JOB changes success
JOB repeat-d197 skipped
JOB lint success
JOB windows-build success
JOB build-test success
JOB scripts-e2e success
JOB deps success
JOB fmt success
JOB release-bin skipped
BASE 51808031119 failed=0
CI NOREGRESS run=51825242278 base=51808031119 known=0
```
報告 commit 312eeb5ac（docs/test-reports/D-283-arrow-keys.md、docs/qa/D-283-arrow-keys.md）。worktree 與分支已移除。

**Done：** PR #800 收尾
**收尾完成：** 2026-12-26 02:13:44
