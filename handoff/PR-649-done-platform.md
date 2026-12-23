**Task ID:** PR-649-done（MAIN-CI-fail-76e62cc69c36）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-76e62cc69c36 的 PR #649（分支 `MAIN-CI-fail-76e62cc69c36-swe-20262257`，head 031d87e6e5faab5faaf42fffca3e27504677fbe0）已由腳本以 merge commit 合入 main（31c96b9da105e0c5c011b5d0a70cdce88d42a0ab），本機 main 已同步。出版：RELEASE SKIP v0.8.0 沒有新的相關變動；v0.9.0 沒有新的相關變動；v0.10.0 沒有新的相關變動；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 649 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 31c96b9da105e0c5c011b5d0a70cdce88d42a0ab^1 031d87e6e5faab5faaf42fffca3e27504677fbe0) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-76e62cc69c36.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-76e62cc69c36.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-649-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #649」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-649 MAIN-CI-fail-76e62cc69c36: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-76e62cc69c36-swe-20262257`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-76e62cc69c36 已經 PR #649 合入 main（31c96b9da105），報告 docs/test-reports/MAIN-CI-fail-76e62cc69c36.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51148143924 commit=031d87e6e5faab5faaf42fffca3e27504677fbe0 branch=MAIN-CI-fail-76e62cc69c36-swe-20262257
JOB changes success
JOB windows-build success
JOB scripts-e2e success
JOB build-test success
JOB fmt success
JOB deps success
JOB lint success
JOB release-bin skipped
BASE 51144881388 failed=0
CI NOREGRESS run=51148143924 base=51144881388 known=0
--- 不帶基準
CI PASS 51148143924
```
報告 commit f8735aab8；usage.md 不需再改；worktree 與分支已移除。

**收尾完成：** 2026-12-23 05:05:35
