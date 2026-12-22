**Task ID:** PR-460-done（MAIN-CI-fail-cd682be20296）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-cd682be20296 的 PR #460（分支 `MAIN-CI-fail-cd682be20296-swe-20261923`，head aa4174873369138d319714a6f86c182827372acd）已由腳本以 merge commit 合入 main（79276fb91d328a652281b848d44a754ecdaea1de），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.7 未滿 120 分鐘（還要 98 分鐘）；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-cd682be20296-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 460 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 79276fb91d328a652281b848d44a754ecdaea1de^1 aa4174873369138d319714a6f86c182827372acd) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-cd682be20296.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-cd682be20296.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-460-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #460」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-460 MAIN-CI-fail-cd682be20296: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-cd682be20296-swe-20261923 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-cd682be20296-swe-20261923`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-cd682be20296 已經 PR #460 合入 main（79276fb91d32），報告 docs/test-reports/MAIN-CI-fail-cd682be20296.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50561889798 base=50560064688 known=0`；全部 job success（含 deps）；合入後 main 73df8c3fc0 deps success。
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-cd682be20296.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-cd682be20296.md（新建，commit 6a7728495）；無使用者入口，未改 usage.md。
- 清理：worktree 已移除；`Deleted branch MAIN-CI-fail-cd682be20296-swe-20261923 (was aa4174873)`。
- lead（wD:pT）已通知。
**收尾完成：** 2026-12-20 10:44
**Done：** 2026-12-20 10:44
