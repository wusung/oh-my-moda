**Task ID:** PR-889-done（MAIN-CI-fail-af129325f87a）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-af129325f87a 的 PR #889（分支 `MAIN-CI-fail-af129325f87a-swe-20262509`，head f03a308a69e1dcdc6c1e82b09f2cb06150d53547）已由腳本以 merge commit 合入 main（05c9cc61d8cf503f9c8025a840c00936c06b80a7），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-af129325f87a-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 889 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 05c9cc61d8cf503f9c8025a840c00936c06b80a7^1 f03a308a69e1dcdc6c1e82b09f2cb06150d53547) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-af129325f87a.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-af129325f87a.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-889-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #889」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-889 MAIN-CI-fail-af129325f87a: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-af129325f87a-swe-20262509 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-af129325f87a-swe-20262509`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-af129325f87a 已經 PR #889 合入 main（05c9cc61d8cf），報告 docs/test-reports/MAIN-CI-fail-af129325f87a.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-27