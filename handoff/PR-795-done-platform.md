**Task ID:** PR-795-done（REGRESS-37f7cf48f）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 REGRESS-37f7cf48f 的 PR #795（分支 `REGRESS-37f7cf48f-rel-swe-20262396`，head 991d12e1c2aceaa4d80de78ddb5614c80dd2a81f）已由腳本以 merge commit 合入 main（0cc3eb8b5e6d800c10391fb2c89d9e570de3c7b9），本機 main 已同步。出版：出版已背景啟動：v0.11.0-rc.2 main 0cc3eb8b5，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 795 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 0cc3eb8b5e6d800c10391fb2c89d9e570de3c7b9^1 991d12e1c2aceaa4d80de78ddb5614c80dd2a81f) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/REGRESS-37f7cf48f.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-37f7cf48f.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-795-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #795」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-795 REGRESS-37f7cf48f: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262396 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d REGRESS-37f7cf48f-rel-swe-20262396`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`REGRESS-37f7cf48f 已經 PR #795 合入 main（0cc3eb8b5e6d），報告 docs/test-reports/REGRESS-37f7cf48f.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51595769260 commit=991d12e1c2aceaa4d80de78ddb5614c80dd2a81f branch=REGRESS-37f7cf48f-rel-swe-20262396
JOB changes success
JOB lint success
JOB deps success
JOB scripts-e2e success
JOB build-test success
JOB fmt success
JOB windows-build success
JOB release-bin skipped
BASE 51579937785 failed=0
CI NOREGRESS run=51595769260 base=51579937785 known=0
```
報告 commit b1b808872（docs/test-reports/REGRESS-37f7cf48f.md、docs/qa/REGRESS-37f7cf48f.md）。worktree 與分支已移除。

**Done：** PR #795 收尾
**收尾完成：** 2026-12-24 22:57:56
