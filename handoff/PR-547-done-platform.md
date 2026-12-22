**Task ID:** PR-547-done（MAIN-CI-fail-e626d1d3cc1a）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-e626d1d3cc1a 的 PR #547（分支 `MAIN-CI-fail-e626d1d3cc1a-swe-20262093`，head 4ee3cf468c6377273b64575ed91aee1731224106）已由腳本以 merge commit 合入 main（357ee338fef5cd09e58c5d777bec3e218196a2f7），本機 main 已同步。出版：RELEASE SKIP v0.8.0 同一狀態 50c8717 先前出版失敗，等修正；v0.9.0 同一狀態 ba72488 先前出版失敗，等修正；新版號 v0.10.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e626d1d3cc1a-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 547 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 357ee338fef5cd09e58c5d777bec3e218196a2f7^1 4ee3cf468c6377273b64575ed91aee1731224106) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-e626d1d3cc1a.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-e626d1d3cc1a.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-547-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #547」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-547 MAIN-CI-fail-e626d1d3cc1a: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e626d1d3cc1a-swe-20262093 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-e626d1d3cc1a-swe-20262093`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-e626d1d3cc1a 已經 PR #547 合入 main（357ee338fef5），報告 docs/test-reports/MAIN-CI-fail-e626d1d3cc1a.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-21 CI NOREGRESS run=50681896273 base=50676072066 known=7（7 個 sa043 失敗均為 base 已知，未回歸）；docs/test-reports/MAIN-CI-fail-e626d1d3cc1a.md 與 docs/qa/MAIN-CI-fail-e626d1d3cc1a.md 已 commit 1f69a6e4e（usage.md 無相關段落，無使用者入口，不改動）；worktree 與分支 MAIN-CI-fail-e626d1d3cc1a-swe-20262093 已清理；lead wD:pT 已通知（不通知 coordinator）。

**Done：** PR #547 MAIN-CI-fail-e626d1d3cc1a 收尾完成，CI 未回歸，報告已歸檔。
