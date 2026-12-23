**Task ID:** PR-721-done（SA-323）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-323 的 PR #721（分支 `SA-323-swe-20262330`，head 5c5c309056f42d94bd9cba511d082ee39592981f）已由腳本以 merge commit 合入 main（2c4fec9e65fdbdade01b293836c887b2e9bc537c），本機 main 已同步。出版：RELEASE SKIP v0.10.0 沒有新的相關變動；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-323-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 721 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 2c4fec9e65fdbdade01b293836c887b2e9bc537c^1 5c5c309056f42d94bd9cba511d082ee39592981f) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-323.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-323.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-721-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #721」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-721 SA-323: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-323-swe-20262330 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-323-swe-20262330`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-323 已經 PR #721 合入 main（2c4fec9e65fd），報告 docs/test-reports/SA-323.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51310262645 commit=5c5c309056f42d94bd9cba511d082ee39592981f branch=SA-323-swe-20262330
JOB changes success
JOB fmt success
JOB windows-build success
JOB deps success
JOB scripts-e2e success
JOB build-test success
JOB lint success
JOB release-bin skipped
BASE 51304963543 failed=0
CI NOREGRESS run=51310262645 base=51304963543 known=0
```
報告 commit c4cc2c933（docs/test-reports/SA-323.md、docs/qa/SA-323.md）。worktree 與分支已移除。

**Done：** PR #721 收尾
**收尾完成：** 2026-12-23 19:01:49
