**Task ID:** RELEASE-PLAN（常設程序）
**From:** coordinator
**To:** pm（wD:pW）
**Background:** 2026-12-07 起多版號線並行（使用者：「併行做 0.1.5」「本來就可以多版本出版的作法」「還要考慮 hotfix 。舊版，用戶手上的版本的」；lead／PM 裁決 /home/ubuntu/Workspace/oh-my-moda/handoff/MULTI-LINE-RELEASE-design-lead-pm.md）。
- 可同時有多條**待正式線**（已出 rc）＋一條**開放線**（新任務）＋多條 **hotfix 線**。新功能版號升 **MINOR**（0.1.4 之後是 0.2.0），hotfix 升 **PATCH**（0.2.0 → 0.2.1）。
- 版號出 rc 即凍結，之後的新任務自動進下一條開放線，PM 不必為此加排除。正式版依序打（最舊的線先），之後其餘線自動 rebase 重出 rc。
- 出版頻率由 lead 與 PM 決定：`/home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md`（改完在檔尾記一行）。
- 查各線與正式版條件：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`（唯讀）。

**一律用指令，不手寫計畫檔：**（每個指令只 commit docs/releases/next.md，最後一行 `PLAN OK …` 必須貼進裁決；沒有就是沒做）
- 排除任務（套用所有線；開放線版號自動）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <TaskID…>`
- 指定開放線版號（例：MAJOR 1.0.0；須大於所有既有版號）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 1.0.0 <排除…>`
- 用戶手上的正式版出 hotfix（修正須先照正常流程進 main 並驗收 Done）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --hotfix v<正式版> <TaskID…>`；移除：同指令不給 TaskID。只支援最近 2 個主線正式版的系列。
- 清除計畫：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --clear`
- 破例把任務歸到某條線：Edit 計畫檔加 `**納入：** <TaskID>@<X.Y.Z>` 並寫理由（唯一允許手改的欄位）。
- backlog 只能用 Edit tool 改（Read 後逐列改）；sed／重導向會被 hook 擋。

**何時處理：**
- 某條線出版 FAIL（revert 衝突、測試失敗），triage 請你排除肇事任務 → 用排除指令。
- 用戶回報已發布版本的缺陷且已在 main 修好並 Done → 用 `--hotfix`。
- 里程碑要出 MAJOR → 指定版號。

**Notes:**
- 不要載入任何 skill（例外：oh-my-moda-workflow）。
- changelog 照 `handoff/RELEASE-NOTES-procedure-pm.md` 寫：每次部署（包括 rc、hotfix）各寫一節，標題使用該版的 semver。
