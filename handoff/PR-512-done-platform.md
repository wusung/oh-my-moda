**Task ID:** PR-512-done（D-071）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-071 的 PR #512（分支 `D-071-swe-20262002`，head 999db91e007ad376b224115a3210cd5f1f627b9c）已由腳本以 merge commit 合入 main（3319376acecae8a68ecd08f97be9d7874a21f7a1），本機 main 已同步。出版：出版已背景啟動：v0.8.0-rc.15 main cc0810ead，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-071-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 512 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 3319376acecae8a68ecd08f97be9d7874a21f7a1^1 999db91e007ad376b224115a3210cd5f1f627b9c) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-071.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-071.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-512-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #512」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-512 D-071: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-071-swe-20262002 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-071-swe-20262002`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-071 已經 PR #512 合入 main（3319376aceca），報告 docs/test-reports/D-071.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50610493137 base=50609939812 known=18`
- 報告：新建 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-071.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/D-071.md（含 review FAIL head 47cb18c7749a 退回紀錄）；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 新增「stop／respawn 送訊號前核對程序身分（D-071）」段；commit 1b2102b4f
- 清理：worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-071-swe-20262002 已移除；分支 D-071-swe-20262002 已以 -d 刪除
- 通知：已以 herdr 通知 lead（wD:pT）
**收尾完成：** 2026-12-20 19:37
**Done：** 2026-12-20 19:37
