**Task ID:** PR-525-done（D-086）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-086 的 PR #525（分支 `D-086-swe-20262047`，head 958928d305c91bb77cc598f991bb700df86a860c）已由腳本以 merge commit 合入 main（51ecc48f7afd016ab2bc745be826d91f64b241ec），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.15 未滿 120 分鐘（還要 80 分鐘）；v0.9.0 距 v0.9.0-rc.4 未滿 120 分鐘（還要 87 分鐘）；新版號 v0.10.0 今天已開過新版號（v0.9.0 切點），每天一次；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-086-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 525 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 51ecc48f7afd016ab2bc745be826d91f64b241ec^1 958928d305c91bb77cc598f991bb700df86a860c) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-086.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-086.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-525-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #525」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-525 D-086: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-20262047 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-086-swe-20262047`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-086 已經 PR #525 合入 main（51ecc48f7afd），報告 docs/test-reports/D-086.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50621334108 base=50619444506 known=5`
- 報告：新建 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-086.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/D-086.md；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 補「.mcp.json 的 approved 旗標不再自動核准（D-086）」段（settings.local.json、reset-project-choices 行為）；commit 78d54f305（只改 usage）
- 清理：worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-20262047 已移除；分支 D-086-swe-20262047 已以 -d 刪除
- 通知：已以 herdr 通知 lead（wD:pT）
**收尾完成：** 2026-12-20 23:44
**Done：** 2026-12-20 23:44
