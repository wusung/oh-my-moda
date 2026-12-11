**Task ID:** RELEASE-PLAN（常設程序）
**From:** coordinator
**To:** pm（wD:pW）；2026-12-10 起出版計畫（規則 1e 規劃、1f 凍結上限、排除）由出版專用臨時 tab rel-pm 執行（scripts/py/rel_start.py 開）
**Background:** 多版號線並行（使用者：「併行做 0.1.5」「本來就可以多版本出版的作法」「還要考慮 hotfix 。舊版，用戶手上的版本的」）。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6。
- 可同時有多條**待正式線**（已切 rc：有切點紀錄或 rc tag，rc.1 尚未成功也算）＋一條**開放線**（尚未切 rc 的新任務）＋多條 **hotfix 線**。新功能版號升 **MINOR**（0.1.4 之後是 0.2.0），hotfix 升 **PATCH**（0.2.0 → 0.2.1）。
- release 分支每個版號只在第一次切 rc 時從 main 切一次（寫切點紀錄）；之後的 rc（含 rc.1 失敗後的重試）＝本線基底（最新 rc；沒有 rc 時＝切點）＋revert（計畫排除、main 已 revert、不屬本線）＋cherry-pick 屬於該線的修正。版號第一次切 rc 即凍結（不論 rc.1 成不成功；使用者 2026-12-08），之後的新任務自動進下一條開放線，PM 不必為此加排除。正式版依序打（最舊的線先），其他線不重切。
- **release.sh 只讀 main 上已 commit 的計畫**：一律用下列指令（會驗證並 commit）；計畫檔不得手改（edit-guard／path-typo-guard 會擋）。
- 出版頻率由 lead 與 PM 決定：`/home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md`（改完在檔尾記一行）。
- 查各線與正式版條件：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`（唯讀）；預覽下一個 rc 會 cherry-pick／revert 什麼：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks [X.Y.Z]`（唯讀）。

**一律用指令，不手寫計畫檔：**（每個指令只 commit docs/releases/next.md，最後一行 `PLAN OK …` 必須貼進裁決；沒有就是沒做）
- 排除任務（套用所有線；開放線版號自動）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <TaskID…>`
- 指定開放線版號（例：MAJOR 1.0.0；須大於所有既有版號）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 1.0.0 <排除…>`
- 用戶手上的正式版出 hotfix（修正須先照正常流程進 main 並驗收 Done）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --hotfix v<正式版> <TaskID…>`；移除：同指令不給 TaskID。只支援最近 2 個主線正式版的系列。
- 破例歸線（整欄取代，不給＝清除；寫理由）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --include <TaskID>[@X.Y.Z] <合併 sha>@X.Y.Z …`。TaskID 不寫 @ 歸最舊的待正式線；**修正分支名不是 `<TaskID>-…` 時**（例：`DEVELOP-REGRESS-*`、`INTEGRATE-*`）用該修正在 main 上的合併 sha（須寫 @版號），否則不會進待正式線。`REGRESS-<部署 hash>-…`、`RELEASE-v<X.Y.Z>-…` 分支自動歸線，不必納入。
- 某些 main 合併不要 cherry-pick 到任何線（整欄取代，不給＝清除）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --skip <合併 sha…>`
- 放棄整條待正式線（任務歸下一條更新的待正式線）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --abandon <X.Y.Z>`；取消：`--abandon -<X.Y.Z>`
- 清除計畫：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --clear`
- backlog 只能用 Edit tool 改（Read 後逐列改）；sed／重導向會被 hook 擋。

**何時處理：**
- 某條線出版 FAIL（revert／cherry-pick 衝突、測試失敗），triage 請你排除肇事任務 → 用排除指令；只想略過某個合併 → `--skip`。
- triage 請你把非 `<TaskID>-…` 分支的修正歸到某線 → `--include <合併 sha>@<版號>`。
- 用戶回報已發布版本的缺陷且已在 main 修好並 Done → 用 `--hotfix`。
- 里程碑要出 MAJOR → 指定版號。

**下一版規劃（推進器規則 1e）：** 版本有 rc 時就規劃下一版。開放線 vX.Y.Z 出現時推進器建 `handoff/RELEASE-PLAN-vX.Y.Z-pm.md`（範本 RELEASE-PLAN-next-template.md）推你；照單上步驟做，Reply 區最後寫 `**規劃完成：** <日期>`。寫之前 release.sh 不會切該版 rc.1。

**Notes:**
- 不要載入任何 skill（例外：oh-my-moda-workflow）。
- changelog 照 `handoff/RELEASE-NOTES-procedure-pm.md` 寫：每次部署（包括 rc、hotfix）各寫一節，標題使用該版的 semver。
