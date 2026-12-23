**Task ID:** PR-618-done（RELEASE-v0.8.0-d122-test）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 RELEASE-v0.8.0-d122-test 的 PR #618（分支 `RELEASE-v0.8.0-d122-test`，head 1a5985684cefe2afbd10dc8a5196aafc619f0a6a）已由腳本以 merge commit 合入 main（6f45ab891c41339bcb417cd91828743f941686c5），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.17 未滿 120 分鐘（還要 76 分鐘）；v0.9.0 距 v0.9.0-rc.6 未滿 120 分鐘（還要 84 分鐘）；v0.10.0 距 v0.10.0-rc.2 未滿 120 分鐘（還要 113 分鐘）；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d122-test-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 618 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 6f45ab891c41339bcb417cd91828743f941686c5^1 1a5985684cefe2afbd10dc8a5196aafc619f0a6a) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/RELEASE-v0.8.0-d122-test.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/RELEASE-v0.8.0-d122-test.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-618-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #618」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-618 RELEASE-v0.8.0-d122-test: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d122-test && git -C /home/ubuntu/Workspace/oh-my-moda branch -d RELEASE-v0.8.0-d122-test`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`RELEASE-v0.8.0-d122-test 已經 PR #618 合入 main（6f45ab891c41），報告 docs/test-reports/RELEASE-v0.8.0-d122-test.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51083464101 commit=1a5985684cefe2afbd10dc8a5196aafc619f0a6a branch=RELEASE-v0.8.0-d122-test
JOB changes success
JOB windows-build success
JOB fmt success
JOB build-test success
JOB scripts-e2e success
JOB deps success
JOB lint success
JOB release-bin skipped
CI ERROR main 最近 100 個 push run 中沒有 aa66f6c6a828 祖先且有 build／test 結果的 run，無基準
--- 不帶基準
CI PASS 51083464101
```
報告 commit 90ebf85e9；教學已存在，未改 usage.md；worktree 與分支已移除。

**Done：** 2026-12-23 04:28:43
**收尾完成：** 2026-12-23 04:28:43
