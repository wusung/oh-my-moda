**Task ID:** PR-845-done（D-187-fix-version-stderr）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-187-fix-version-stderr 的 PR #845（分支 `D-187-fix-version-stderr-swe-20262463`，head 33e833c50f8c7df80a8db33bb974e52108281432）已由腳本以 merge commit 合入 main（46185a5349033de0653ee333181616ef91e343d4），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 845 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 46185a5349033de0653ee333181616ef91e343d4^1 33e833c50f8c7df80a8db33bb974e52108281432) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-187-fix-version-stderr.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-187-fix-version-stderr.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-845-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #845」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-845 D-187-fix-version-stderr: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-187-fix-version-stderr-swe-20262463`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-187-fix-version-stderr 已經 PR #845 合入 main（46185a534903），報告 docs/test-reports/D-187-fix-version-stderr.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51880022751 commit=33e833c50f8c7df80a8db33bb974e52108281432 branch=D-187-fix-version-stderr-swe-20262463
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB lint success
JOB fmt success
JOB windows-build success
JOB deps success
JOB build-test success
JOB release-bin skipped
BASE 51872412562 failed=0
CI NOREGRESS run=51880022751 base=51872412562 known=0
```
報告 commit 207ff7ee4（docs/test-reports/D-187-fix-version-stderr.md、docs/qa/D-187-fix-version-stderr.md）。worktree 與分支已移除。

**Done：** PR #845 收尾
**收尾完成：** 2026-12-26 10:14:08
