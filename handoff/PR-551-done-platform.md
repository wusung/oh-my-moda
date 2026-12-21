**Task ID:** PR-551-done（SA-064）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-064 的 PR #551（分支 `SA-064-swe-20262101`，head 6a1efcd9bfb43785e9cea7ee513aa2c3282b5936）已由腳本以 merge commit 合入 main（5c0b83b031065c5e8d90f43c996975f0bbeebfba），本機 main 已同步。出版：出版已背景啟動：v0.9.0-rc.5 main 5c0b83b03，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-064-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 551 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 5c0b83b031065c5e8d90f43c996975f0bbeebfba^1 6a1efcd9bfb43785e9cea7ee513aa2c3282b5936) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-064.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-064.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-551-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #551」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-551 SA-064: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262101 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-064-swe-20262101`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-064 已經 PR #551 合入 main（5c0b83b03106），報告 docs/test-reports/SA-064.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾未完成（阻塞於 clean-up）：** 2026-12-21 CI NOREGRESS run=50692300141 base=50685983479 known=7（7 個 sa043 失敗均為 base 已知，未回歸）；docs/test-reports/SA-064.md 與 docs/qa/SA-064.md 檔尾已追加 `## PR #551` 段落（usage.md 第 543 行已有「ommd auth 子命令（SA-221 / SA-064 / REQ-221）」段，不重複）；已 commit f370261ee（僅 pathspec 兩份報告檔）。

**阻塞：** `git worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262101` 失敗（rc=128）：worktree 內有未追蹤檔案 `PR-body-SA-064.md`（PR #551 的 PR body 紀錄）。未使用 `--force`，故分支 `SA-064-swe-20262101` 也未刪除（branch -d rc=1）。

**下一步：** 交給 triage 處理 worktree 內 untracked 檔案的處置與分支刪除；清理完成後再補通知 lead wD:pT（本次不通知，不通知 coordinator）。

**Done（coordinator 代辦 2026-12-21）：** worktree 內唯一的未追蹤檔（PR body 紀錄，GitHub PR 上已有）移到 /home/ubuntu/.local/state/oh-my-moda/wt-untracked-backup/20261221/，`git worktree remove`（未用 --force）與 `git branch -d SA-064-swe-20262101`（已合入）完成。

**收尾完成：2026-12-21 17:10:28**
