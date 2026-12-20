**Task ID:** PR-503-done（SA-084）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-084 的 PR #503（分支 `SA-084-swe-20261986`，head bc4549b49df57110506a53ec7568bc2fa8f4c9f9）已由腳本以 merge commit 合入 main（6294e46f12c1a78b505a766e5a1a91f9e5217113），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.12 未滿 120 分鐘（還要 93 分鐘）；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 503 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 6294e46f12c1a78b505a766e5a1a91f9e5217113^1 bc4549b49df57110506a53ec7568bc2fa8f4c9f9) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-084.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-084.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-503-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #503」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-503 SA-084: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261986 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-084-swe-20261986`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-084 已經 PR #503 合入 main（6294e46f12c1），報告 docs/test-reports/SA-084.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50590138197 base=- known=0`（純文件，build-test SKIPPED）。
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-084.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-084.md 檔尾追加「## PR #503（Redo，純文件）」，含 merge-guard 退回紀錄（commit cb4631548）；無行為改動，未改 usage.md。
- 清理：worktree 已移除；`Deleted branch SA-084-swe-20261986 (was bc4549b49)`。
- lead（wD:pT）已通知（含 qa 重驗提醒）。
**收尾完成：** 2026-12-20 16:08
**Done：** 2026-12-20 16:08
