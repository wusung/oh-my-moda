**Task ID:** PR-312-done（pr/ci-fail-before-review）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 pr/ci-fail-before-review 的 PR #312（分支 `pr/ci-fail-before-review`，head 6884c4ec959f）已由腳本以 merge commit 合入 main（0c271155f8b931a8c02966d5e941bd967512b85a），本機 main 已同步。出版：RELEASE SKIP v0.7.0 沒有新的相關變動；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/PR-312-review.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 312 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 0c271155f8b931a8c02966d5e941bd967512b85a^1 6884c4ec959f) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/PR-312.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/PR-312.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-312-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #312」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-312 pr/ci-fail-before-review: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /tmp/claude-1000/.../scratchpad/wt-cifirst && git -C /home/ubuntu/Workspace/oh-my-moda branch -d pr/ci-fail-before-review`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`pr/ci-fail-before-review 已經 PR #312 合入 main（0c271155f8b9），報告 docs/test-reports/PR-312.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-18 15:08:46
**Done：** 2026-12-18 15:08:46

Step 6 已送訊息給 lead agent wD:pT，回傳 agent_prompted（訊息已送達），lead agent 保持 done（state_change_seq 26975），通知送達成功。
