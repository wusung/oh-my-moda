**Task ID:** PR-815-done（MAIN-CI-fail-791cf033a2a2）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-791cf033a2a2 的 PR #815（分支 `MAIN-CI-fail-791cf033a2a2-swe-20262429`，head 6a5e70dd650b328bdb42e519c190227eded75ff3）已由腳本以 merge commit 合入 main（c307e67e67a8362bf3554fce611c89b5239b3b3d），本機 main 已同步。出版：出版待同意（0.11.0-rc.4：無同意檔 RC-consent-0.11.0-rc.4.md）：未啟動 release.sh（只跑 --dry-check）。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 815 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base c307e67e67a8362bf3554fce611c89b5239b3b3d^1 6a5e70dd650b328bdb42e519c190227eded75ff3) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-791cf033a2a2.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-791cf033a2a2.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-815-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #815」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-815 MAIN-CI-fail-791cf033a2a2: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-791cf033a2a2-swe-20262429 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-791cf033a2a2-swe-20262429`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-791cf033a2a2 已經 PR #815 合入 main（c307e67e67a8），報告 docs/test-reports/MAIN-CI-fail-791cf033a2a2.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51690590055 commit=6a5e70dd650b328bdb42e519c190227eded75ff3 branch=MAIN-CI-fail-791cf033a2a2-swe-20262429
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB deps success
JOB windows-build success
JOB lint success
JOB build-test success
JOB fmt success
JOB release-bin skipped
BASE 51681504631 failed=1
BASEFAIL sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
FIXED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
CI NOREGRESS run=51690590055 base=51681504631 known=1
```
報告 commit 3f2a8db85（docs/test-reports/MAIN-CI-fail-791cf033a2a2.md、docs/qa/MAIN-CI-fail-791cf033a2a2.md）。worktree 與分支已移除。

**Done：** PR #815 收尾
**收尾完成：** 2026-12-25 09:00:54
