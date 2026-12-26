**Task ID:** PR-852-done（D-292）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-292 的 PR #852（分支 `D-292-swe-20262474`，head 029df54f36f4bc289501ee000b20c6d20ef53618）已由腳本以 merge commit 合入 main（a3e947849600a50e1197649c579497a19a5a4624），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-292-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 852 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base a3e947849600a50e1197649c579497a19a5a4624^1 029df54f36f4bc289501ee000b20c6d20ef53618) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-292.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-292.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-852-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #852」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-852 D-292: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-292-swe-20262474 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-292-swe-20262474`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-292 已經 PR #852 合入 main（a3e947849600），報告 docs/test-reports/D-292.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51920664953 commit=029df54f36f4bc289501ee000b20c6d20ef53618 branch=D-292-swe-20262474
JOB changes success
JOB repeat-d197 skipped
JOB lint success
JOB scripts-e2e success
JOB deps success
JOB fmt success
JOB windows-build success
JOB build-test success
JOB release-bin skipped
BASE 51905126793 failed=0
CI NOREGRESS run=51920664953 base=51905126793 known=0
```
報告 commit 706992402（docs/test-reports/D-292.md、docs/qa/D-292.md）。worktree 與分支已移除。

**Done：** PR #852 收尾
**收尾完成：** 2026-12-26 16:53:31
