**Task ID:** PR-656-done（RELEASE-v0.8.0-d164-d165）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 RELEASE-v0.8.0-d164-d165 的 PR #656（分支 `RELEASE-v0.8.0-d164-d165`，head 476c962cab81999932965be5e4f6c62c560ba90c）已由腳本以 merge commit 合入 main（ca981ca76a32d31b1c2a40a0d24188b5418ba8f1），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.20 未滿 120 分鐘（還要 75 分鐘）；v0.9.0 距 v0.9.0-rc.9 未滿 120 分鐘（還要 83 分鐘）；v0.10.0 距 v0.10.0-rc.4 未滿 120 分鐘（還要 114 分鐘）；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d164-d165-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 656 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base ca981ca76a32d31b1c2a40a0d24188b5418ba8f1^1 476c962cab81999932965be5e4f6c62c560ba90c) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/RELEASE-v0.8.0-d164-d165.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/RELEASE-v0.8.0-d164-d165.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-656-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #656」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-656 RELEASE-v0.8.0-d164-d165: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d164-d165 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d RELEASE-v0.8.0-d164-d165`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`RELEASE-v0.8.0-d164-d165 已經 PR #656 合入 main（ca981ca76a32），報告 docs/test-reports/RELEASE-v0.8.0-d164-d165.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51169475572 commit=476c962cab81999932965be5e4f6c62c560ba90c branch=RELEASE-v0.8.0-d164-d165
JOB changes success
JOB deps success
JOB build-test success
JOB fmt success
JOB windows-build success
JOB scripts-e2e success
JOB lint success
JOB release-bin skipped
BASE 51165799716 failed=0
CI NOREGRESS run=51169475572 base=51165799716 known=0
```
報告 commit 1e36d97c5；usage.md 不需再改；worktree 與分支已移除。

**Done：** 2026-12-23 07:53:13
**收尾完成：** 2026-12-23 07:53:13
