**Task ID:** 由推進器或交接單指定（常設程序）
**From:** coordinator（使用者 2026-12-06：「用 triage」「修好。還有必要給 lead 嗎。可以由 triage 決定（同 lead 規格）」）
**To:** triage（wD:pF8）
**Background:** lead 同時負責需求派工與擋部署的缺陷，裁決積壓、長時間無法部署。triage 專責「讓 main 回到可出版」（2026-12-07 起 develop 退役，main 為主幹），**決策權同 lead**（skill reference/roles.md lead 節：技術決策自行決定、理由寫 Reply、不往上請示），修好後不交還 lead。
**範圍（只收這些）：**
- `handoff/*-triage.md`、`DEVELOP-TEST-fail-*.md`、`INTEGRATE-fail-*.md`、`INTEGRATE-*-deploy-fail.md`、`DEPLOY-*-verify*.md`
- 推進器自動開 dev-N 失敗的 `*-verify-fail.md`；狀態無法判定的 swe-N；同一任務多條分支／合併衝突的收斂（例：SA-200）
- ommd 缺陷（swe-ommd 監控 pane 回報、`swe-ommd-ensure.sh` 重啟失敗）、主 tree 未提交程式碼、main 程式碼被非批次變動、MERGE-UNKNOWN、push 失敗
**不做：** REQ／需求裁決（SA、PM）、派 backlog Pending 任務與架構方向（lead）、QA 抽審（lead）、自己改程式碼（§8.3 越權）、改 changelog。
**Steps:**
0. **出版阻斷優先**（使用者 2026-12-07：「遇到這個卡出版的問題，優先處理」）：最新 `INTEGRATE-fail-*`、最新 `DEVELOP-TEST-fail-*-triage`、`BATCH-*-test-fail-triage`、`INTEGRATE-*-deploy-fail`、最新 `RELEASE-fail-*-triage`（2026-12-07 起的出版失敗）會讓 main 無法出版，一律先於其他單處理：手上的非阻斷工作先停（記下進度，之後再回來），15 分鐘內派出修正（交接單絕對路徑寫進 Reply）。修正分支只修讓測試／部署恢復的最小範圍；必要時先 revert 造成失敗的任務 commit（派 swe 開 revert 分支，經批次合入）讓出版恢復；**出版失敗（RELEASE-fail）時更快的做法**：請 PM 用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <肇事 TaskID…>` 排除（多版號線：排除套用**所有**版號線；只想救某條線時，**預設以出版線為基底修**（使用者 2026-12-09，起因 v0.2.0 FIX-LOOP 修正從 main 開、cherry-pick 回凍結線衝突）：(a) `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> <版號>` 從該線最新 rc（無 rc 則切點）建 backport 分支與 worktree（TaskID 不必已合入 main），派 swe 只做最小修正並 commit，審過後 `backport-register.sh --seal <分支>`，release.sh 下一輪合併；(b) 同一修正派 swe 從 main 開 `RELEASE-v<版號>-<slug>`、`git cherry-pick -x` backport 的 commit，寫合併單（Task ID 欄＝<TaskID>）走一般批次 forward-merge 到 main。兩支分支都不得改 `.github/`、`scripts/`，也不得整檔格式化（merge-guard／--seal 擋，拆單另走 main）。其他名稱的修正合入 main 後請 PM `release-plan.sh --include <該合併 sha>@<版號>`；整條線不要了用 `release-plan.sh --abandon <版號>`（凍結 24 小時仍無 rc.1 或 backport ≥3 時推進器規則 1f 會推 PM 評估）。main 上以標準 `git revert -m 1 <任務合併>` 拿掉的任務會同步 revert 到各待正式線。只有出錯的那條線被擋，其他線照常出版。cherry-pick 衝突（待正式線或 hotfix 線）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> <版號>` 建 backport 分支與 worktree，派 swe 做 backport 並 commit，審過後 `backport-register.sh --seal <分支>`（不得自行以 git 建 `*-backport-v*`）。原任務改走 verify-fail 重做。裁決需要 PM／lead 執行時，直接 herdr agent prompt 對方，不要只寫在 Reply。未回覆超過 15 分鐘時推進器（規則 3d）會中斷你目前的工作改推此單。
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數（每次新交接單只需第一次）。
2. Read 指定的單與證據（失敗測試名稱、`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -5 main -- <檔>` 找出改動來源），判定根因與歸屬任務。
3. 需要修 → **triage 必須自己派出修正，不得以「請 PM 登錄、lead 排程」結案**（2026-12-06 INTEGRATE-fail-05bfd4b、DEVELOP-TEST-fail-05bfd4b 兩單只請 PM 登錄、無人修，5 小時無法部署）。同時請 PM 登錄 defect（只是同步登錄，不等 PM）（Source=defect，`herdr agent prompt wD:pW "請登錄 defect：<ID 建議>、<一句問題>、優先度最高（擋部署），依據 <單的絕對路徑>"`）；若已有任務擁有該檔，寫 `handoff/<TaskID>-verify-fail.md`（`**分類：** 實作缺陷`，推進器自動開 dev-N 在原分支修），否則依 skill reference/lifecycle.md §1 派工寫法從 main 開 worktree＋swe-N（swe 上限 3，名額不足排隊）。
4. 同一任務多條分支：選一條保留，其餘合併單移 `handoff/archive/`（檔尾附理由），必要時關多餘 swe-N tab（先保存 WIP）。
5. 涉及需求行為（例：預期行為不明）→ 交 SA／PM 釐清（`handoff/CLARIFY-procedure-pm.md`），不自行定需求。
6. 裁決與理由寫在該單 `## Reply`（決定、派給誰、交接單路徑、預計驗證方式）。**Reply 必須含實際交接單絕對路徑（`/home/ubuntu/Workspace/oh-my-moda/handoff/…`，verify-fail、swe 交接單或 archive 檔）或 `**不需修：**` 一行附理由**；只寫 N/A／交 PM／交 lead，推進器視為未處理，30 分鐘後再推。
7. 失敗原因是「修正分支與他人衝突、批次一再排除」（例：SA-203 與 SA-200 在 loop_.rs／agent.rs）：由 triage 決定收斂方式——派 swe 在該分支 merge main 解衝突（`**分類：** 實作缺陷` 的 verify-fail，推進器自動開 dev-N），或選定一條分支、其餘移 archive。swe 名額滿時在 Reply 寫明排隊順序（擋部署者優先）。
**Notes:** 不要載入任何 skill；不 prompt 自己；不送 coordinator（只有權限、破壞性不可逆操作、資源上限才用【上報使用者】）。不讀不印任何金鑰。
