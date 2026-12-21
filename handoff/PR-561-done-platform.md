**Task ID:** PR-561-done（SA-209-swe-ommd-edit-failure-defect）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-209-swe-ommd-edit-failure-defect 的 PR #561（分支 `SA-209-swe-ommd-edit-failure-defect-swe-20262126`，head fa0bddca11689c071ab574fc2ee403014e462511）已由腳本以 merge commit 合入 main（bf0cad0de0dc6c9095e5a7fd2fd34f4c7f215262），本機 main 已同步。出版：出版已背景啟動：v0.9.0-rc.5 main b86d3ab32，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 561 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base bf0cad0de0dc6c9095e5a7fd2fd34f4c7f215262^1 fa0bddca11689c071ab574fc2ee403014e462511) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-209-swe-ommd-edit-failure-defect.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-209-swe-ommd-edit-failure-defect.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-561-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #561」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-561 SA-209-swe-ommd-edit-failure-defect: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20262126 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-209-swe-ommd-edit-failure-defect-swe-20262126`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-209-swe-ommd-edit-failure-defect 已經 PR #561 合入 main（bf0cad0de0dc），報告 docs/test-reports/SA-209-swe-ommd-edit-failure-defect.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-21 CI NOREGRESS run=50703442358 base=50699277576 known=7（7 個 sa043 失敗均為 base 已知，未回歸）；docs/test-reports/SA-209-swe-ommd-edit-failure-defect.md 與 docs/qa/SA-209-swe-ommd-edit-failure-defect.md 檔尾已追加 `## PR #561` 段落，已 commit f2d2e4c47（usage.md 無 SA-209 段落，無使用者入口，不改動）；worktree SA-209-swe-ommd-edit-failure-defect-swe-20262126 與分支 SA-209-swe-ommd-edit-failure-defect-swe-20262126 已清理；lead wD:pT 已通知（不通知 coordinator）。

**Done：** PR #561 SA-209-swe-ommd-edit-failure-defect 收尾完成，CI 未回歸，報告已歸檔。
