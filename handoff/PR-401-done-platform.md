**Task ID:** PR-401-done（OMMD-UTF8-ERROR）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 OMMD-UTF8-ERROR 的 PR #401（分支 `OMMD-UTF8-ERROR-swe-20261850`，head 3064f9d0d3f01059c0c90795d81a4807dddc176e）已由腳本以 merge commit 合入 main（481b607210bf587e02303645bc2264b0f800c683），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 0fdda88 先前出版失敗，等修正；v0.8.0 同一狀態 d57d065 先前出版失敗，等修正；新版號 v0.9.0 今天已開過新版號（v0.8.0 切點），每天一次；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 401 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 481b607210bf587e02303645bc2264b0f800c683^1 3064f9d0d3f01059c0c90795d81a4807dddc176e) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/OMMD-UTF8-ERROR.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/OMMD-UTF8-ERROR.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-401-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #401」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-401 OMMD-UTF8-ERROR: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261850 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d OMMD-UTF8-ERROR-swe-20261850`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`OMMD-UTF8-ERROR 已經 PR #401 合入 main（481b607210bf），報告 docs/test-reports/OMMD-UTF8-ERROR.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
**收尾完成：** 2026-12-19 22:32:35
**Done：** 2026-12-19 22:32:35（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）
