**Task ID:** PR-642-done（SA-252）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-252 的 PR #642（分支 `SA-252-swe-20262252`，head 355146bb88825c9fad67de122aeee3711c2a085e）已由腳本以 merge commit 合入 main（1a8bce9d1579ff2bc96e69828da1eb55916ea386），本機 main 已同步。出版：RELEASE SKIP 出版暫停中（/home/ubuntu/.local/state/oh-my-moda/release/hold：RELEASE-hold-merge-window 第一批 #642 #662 #631（coordinator 2026-12-23 07:44:48，解除條件：rel-triage 在單上寫「可解除」））。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 642 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 1a8bce9d1579ff2bc96e69828da1eb55916ea386^1 355146bb88825c9fad67de122aeee3711c2a085e) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-252.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-252.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-642-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #642」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-642 SA-252: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262252 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-252-swe-20262252`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-252 已經 PR #642 合入 main（1a8bce9d1579），報告 docs/test-reports/SA-252.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51130418139 commit=355146bb88825c9fad67de122aeee3711c2a085e branch=SA-252-swe-20262252
JOB changes success
JOB fmt success
JOB build-test success
JOB scripts-e2e success
JOB lint success
JOB windows-build success
JOB deps success
JOB release-bin skipped
BASE 51124783629 failed=0
CI NOREGRESS run=51130418139 base=51124783629 known=0
```
報告 commit 7c45e425a（docs/test-reports/SA-252.md、docs/qa/SA-252.md）；使用教學 c488adaf2。worktree 與分支原已不存在。

**Done：** PR #642 收尾
**收尾完成：** 2026-12-23 08:32:35
