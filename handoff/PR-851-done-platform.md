**Task ID:** PR-851-done（REGRESS-46185a534）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 REGRESS-46185a534 的 PR #851（分支 `REGRESS-46185a534-rel-swe-20262471`，head 34e9ae678fad335db8a63a275c78f00f45c3e15a）已由腳本以 merge commit 合入 main（ac1edac92e3f8255dacb5dbb59b2e44e71267164），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-46185a534-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 851 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base ac1edac92e3f8255dacb5dbb59b2e44e71267164^1 34e9ae678fad335db8a63a275c78f00f45c3e15a) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/REGRESS-46185a534.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-46185a534.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-851-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #851」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-851 REGRESS-46185a534: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-46185a534-rel-swe-20262471 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d REGRESS-46185a534-rel-swe-20262471`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`REGRESS-46185a534 已經 PR #851 合入 main（ac1edac92e3f），報告 docs/test-reports/REGRESS-46185a534.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51914718647 commit=34e9ae678fad335db8a63a275c78f00f45c3e15a branch=REGRESS-46185a534-rel-swe-20262471
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB build-test success
JOB windows-build success
JOB lint success
JOB deps success
JOB fmt success
JOB release-bin skipped
BASE 51893966886 failed=0
CI NOREGRESS run=51914718647 base=51893966886 known=0
```
報告 commit f16b3a533（docs/test-reports/REGRESS-46185a534.md、docs/qa/REGRESS-46185a534.md）。worktree 與分支已移除。

**Done：** PR #851 收尾
**收尾完成：** 2026-12-26 16:12:30
