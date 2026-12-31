**Task ID:** PR-997-done（D-238）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-238 的 PR #997（分支 `D-238-swe-20262645`，head 897c471fb49f7950aac2266c3ca8c713a4b3e03a）已由腳本以 merge commit 合入 main（67f4dba0592de54fb3b650f914310aab0017aa8d），本機 main 已同步。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-238-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 997 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 67f4dba0592de54fb3b650f914310aab0017aa8d^1 897c471fb49f7950aac2266c3ca8c713a4b3e03a) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-238.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-238.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-997-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #997」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-997 D-238: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-238-swe-20262645 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-238-swe-20262645`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-238 已經 PR #997 合入 main（67f4dba0592d），報告 docs/test-reports/D-238.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：2026-12-30 05:10:59**
