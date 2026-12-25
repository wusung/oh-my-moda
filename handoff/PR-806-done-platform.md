**Task ID:** PR-806-done（REGRESS-37f7cf48f）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 REGRESS-37f7cf48f 的 PR #806（分支 `REGRESS-37f7cf48f-rel-swe-20262407`，head e21f36f21f841474a56a5c5ade2e190add6bb03b）已由腳本以 merge commit 合入 main（a036d9e78643529918fc4fc9a5733344974c7d90），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 806 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base a036d9e78643529918fc4fc9a5733344974c7d90^1 e21f36f21f841474a56a5c5ade2e190add6bb03b) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/REGRESS-37f7cf48f.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-37f7cf48f.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-806-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #806」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-806 REGRESS-37f7cf48f: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262407 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d REGRESS-37f7cf48f-rel-swe-20262407`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`REGRESS-37f7cf48f 已經 PR #806 合入 main（a036d9e78643），報告 docs/test-reports/REGRESS-37f7cf48f.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51836477805 commit=e21f36f21f841474a56a5c5ade2e190add6bb03b branch=REGRESS-37f7cf48f-rel-swe-20262407
JOB changes success
JOB repeat-d197 skipped
JOB build-test success
JOB fmt success
JOB lint success
JOB scripts-e2e success
JOB windows-build success
JOB deps success
JOB release-bin skipped
BASE 51808031119 failed=0
CI NOREGRESS run=51836477805 base=51808031119 known=0
```
報告 commit e2786c91f（docs/test-reports/REGRESS-37f7cf48f.md、docs/qa/REGRESS-37f7cf48f.md）。worktree 與分支已移除。

**Done：** PR #806 收尾
**收尾完成：** 2026-12-26 03:46:19
