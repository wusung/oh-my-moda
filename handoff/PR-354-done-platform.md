**Task ID:** PR-354-done（FIX-instance-test-race）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 FIX-instance-test-race 的 PR #354（分支 `FIX-instance-test-race`，head d6023a433a48a1080a155de7f03dc410321cd717）已由腳本以 merge commit 合入 main（a45adac96ddfdb00a04f4a9d9b5adb3c617052f2），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 8702a10 先前出版失敗，等修正；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-instance-test-race-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 354 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base a45adac96ddfdb00a04f4a9d9b5adb3c617052f2^1 d6023a433a48a1080a155de7f03dc410321cd717) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/FIX-instance-test-race.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/FIX-instance-test-race.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-354-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #354」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-354 FIX-instance-test-race: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-race && git -C /home/ubuntu/Workspace/oh-my-moda branch -d FIX-instance-test-race`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`FIX-instance-test-race 已經 PR #354 合入 main（a45adac96ddf），報告 docs/test-reports/FIX-instance-test-race.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-19 04:01:10
**Done：** 2026-12-19 04:01:10

herdr 通知 lead（wD:pT）：「FIX-instance-test-race 已經 PR #354 合入 main（a45adac96ddf），報告 docs/test-reports/FIX-instance-test-race.md」。agent_status 為 done，state_change_seq:28668，訊息已送達。不通知 coordinator。