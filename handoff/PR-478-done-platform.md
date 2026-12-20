**Task ID:** PR-478-done（D-059）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-059 的 PR #478（分支 `D-059-swe-20261941`，head bdc25ad7f970cab76f45ed0103cd62abdb90a3ca）已由腳本以 merge commit 合入 main（cd3a3142b3e68c260336720e9efc571de28e63ee），本機 main 已同步。出版：出版已背景啟動：v0.8.0-rc.9 main d8f691915，結果見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後一行。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-059-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 478 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base cd3a3142b3e68c260336720e9efc571de28e63ee^1 bdc25ad7f970cab76f45ed0103cd62abdb90a3ca) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-059.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-059.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-478-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #478」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-478 D-059: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-059-swe-20261941 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-059-swe-20261941`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-059 已經 PR #478 合入 main（cd3a3142b3e6），報告 docs/test-reports/D-059.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50570482505 base=50568777854 known=0`；全部 job success。
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-059.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/D-059.md（新建）；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 新增「### 計畫檔預設目錄正確展開 ~（D-059）」（commit acb1eb09d）。
- 清理：worktree 已移除；`Deleted branch D-059-swe-20261941 (was bdc25ad7f)`。
- lead（wD:pT）已通知。
**收尾完成：** 2026-12-20 12:12
**Done：** 2026-12-20 12:12
