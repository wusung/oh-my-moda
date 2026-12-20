**Task ID:** PR-472-done（OMMD-UTF8-ERROR）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 OMMD-UTF8-ERROR 的 PR #472（分支 `OMMD-UTF8-ERROR-swe-20261932`，head 2bda83212f7d0ee9e41b2e5d03abb31b8867555f）已由腳本以 merge commit 合入 main（b95407b98b51baebd7112ea925833464d9898c7b），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.8 未滿 120 分鐘（還要 73 分鐘）；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 472 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base b95407b98b51baebd7112ea925833464d9898c7b^1 2bda83212f7d0ee9e41b2e5d03abb31b8867555f) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/OMMD-UTF8-ERROR.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/OMMD-UTF8-ERROR.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-472-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #472」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-472 OMMD-UTF8-ERROR: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261932 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d OMMD-UTF8-ERROR-swe-20261932`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`OMMD-UTF8-ERROR 已經 PR #472 合入 main（b95407b98b51），報告 docs/test-reports/OMMD-UTF8-ERROR.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50566813119 base=50565125846 known=0`；全部 job success。
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/OMMD-UTF8-ERROR.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/OMMD-UTF8-ERROR.md 檔尾追加「## PR #472（Redo）」；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 新增「### Grep 工具搜尋非 UTF-8 檔案（OMMD-UTF8-ERROR）」（commit e938ab62c）。
- 清理：worktree 已移除；`Deleted branch OMMD-UTF8-ERROR-swe-20261932 (was 2bda83212)`。
- lead（wD:pT）已通知。
**收尾完成：** 2026-12-20 11:58
**Done：** 2026-12-20 11:58
