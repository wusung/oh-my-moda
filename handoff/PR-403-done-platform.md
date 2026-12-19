**Task ID:** PR-403-done（SA-060-swe-ommd-handoff-location-defect）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-060-swe-ommd-handoff-location-defect 的 PR #403（分支 `SA-060-swe-ommd-handoff-location-defect-swe-20261853`，head 2fd6f54627e59ccf1d79a3325835b5d7fabe6eed）已由腳本以 merge commit 合入 main（ad8a9ab49183c7168e67d104e034c449ec73a9ed），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 0fdda88 先前出版失敗，等修正；v0.8.0 同一狀態 d57d065 先前出版失敗，等修正；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-handoff-location-defect-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 403 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base ad8a9ab49183c7168e67d104e034c449ec73a9ed^1 2fd6f54627e59ccf1d79a3325835b5d7fabe6eed) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-060-swe-ommd-handoff-location-defect.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-060-swe-ommd-handoff-location-defect.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-403-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #403」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-403 SA-060-swe-ommd-handoff-location-defect: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-handoff-location-defect-swe-20261853 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-060-swe-ommd-handoff-location-defect-swe-20261853`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-060-swe-ommd-handoff-location-defect 已經 PR #403 合入 main（ad8a9ab49183），報告 docs/test-reports/SA-060-swe-ommd-handoff-location-defect.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-20 00:11:13
**Done：** 2026-12-20 00:11:13