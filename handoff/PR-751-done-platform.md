**Task ID:** PR-751-done（D-236）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-236 的 PR #751（分支 `D-236-swe-20262360`，head 75d31791dbdc27246c2d7c4d80b2e48623602b02）已由腳本以 merge commit 合入 main（0669eda243c41e3b735ef5627786d197d501c548），本機 main 已同步。出版：RELEASE SKIP v0.10.0 沒有新的相關變動；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-236-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 751 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 0669eda243c41e3b735ef5627786d197d501c548^1 75d31791dbdc27246c2d7c4d80b2e48623602b02) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-236.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-236.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-751-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #751」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-751 D-236: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-236-swe-20262360 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-236-swe-20262360`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-236 已經 PR #751 合入 main（0669eda243c4），報告 docs/test-reports/D-236.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51460231870 commit=75d31791dbdc27246c2d7c4d80b2e48623602b02 branch=D-236-swe-20262360
JOB changes success
JOB build-test success
JOB fmt success
JOB deps success
JOB lint success
JOB scripts-e2e success
JOB windows-build success
JOB release-bin skipped
BASE 51454815863 failed=1
BASEFAIL d198_queue_edges::shrinking_below_the_threshold_keeps_everything
FIXED d198_queue_edges::shrinking_below_the_threshold_keeps_everything
CI NOREGRESS run=51460231870 base=51454815863 known=1
```
報告 commit 041de8a0f（docs/test-reports/D-236.md、docs/qa/D-236.md）。worktree 與分支已移除。

**Done：** PR #751 收尾
**收尾完成：** 2026-12-24 07:21:21
