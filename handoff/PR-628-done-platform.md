**Task ID:** PR-628-done（RELEASE-v0.8.0-d123-update）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 RELEASE-v0.8.0-d123-update 的 PR #628（分支 `RELEASE-v0.8.0-d123-update`，head a53c7feb5112c856c937aabb0bbdb5211a45257e）已由腳本以 merge commit 合入 main（b52b36ea99774400e1d29a926504bb418d5dd4d8），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.17 未滿 120 分鐘（還要 41 分鐘）；v0.9.0 距 v0.9.0-rc.6 未滿 120 分鐘（還要 50 分鐘）；v0.10.0 距 v0.10.0-rc.2 未滿 120 分鐘（還要 78 分鐘）；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d123-update-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 628 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base b52b36ea99774400e1d29a926504bb418d5dd4d8^1 a53c7feb5112c856c937aabb0bbdb5211a45257e) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/RELEASE-v0.8.0-d123-update.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/RELEASE-v0.8.0-d123-update.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-628-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #628」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-628 RELEASE-v0.8.0-d123-update: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d123-update && git -C /home/ubuntu/Workspace/oh-my-moda branch -d RELEASE-v0.8.0-d123-update`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`RELEASE-v0.8.0-d123-update 已經 PR #628 合入 main（b52b36ea9977），報告 docs/test-reports/RELEASE-v0.8.0-d123-update.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51096126962 commit=a53c7feb5112c856c937aabb0bbdb5211a45257e branch=RELEASE-v0.8.0-d123-update
JOB changes success
JOB scripts-e2e success
JOB build-test success
JOB fmt success
JOB lint success
JOB deps success
JOB windows-build success
JOB release-bin skipped
BASE 51087367948 failed=0
CI NOREGRESS run=51096126962 base=51087367948 known=0
--- 不帶基準
CI PASS 51096126962
```
報告 commit dd2d15384；教學已存在，未改 usage.md；worktree 與分支已移除。

**Done：** 2026-12-23 04:28:43
**收尾完成：** 2026-12-23 04:28:43
