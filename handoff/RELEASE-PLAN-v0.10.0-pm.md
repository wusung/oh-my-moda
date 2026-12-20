**Task ID:** RELEASE-PLAN-v0.10.0
**From:** 推進器（規則 1e，2026-12-20 18:06:44）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.9.0（切點 69ad4f6，rc.1 尚未成功；最新 rc tag v0.8.0-rc.13）），功能凍結；之後合入 main 的新任務歸開放線 **v0.10.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.10.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.10.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.10.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.10.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.10.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.10.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.10.0（MINOR，預設）。計畫檔版號原為 0.9.0，已改為 0.10.0。release-status：v0.8.0 rc.13 等回歸；v0.9.0 已凍結（切點 69ad4f6），rc.1 失敗、等 D-076 載具；v0.10.0 開放線，任務目前只有 BOOT-3，picks=0。dry-check 顯示「v0.10.0 開放線等 v0.9.0 rc.1」，所以 v0.9.0 rc.1 成功前不會切 v0.10.0。

**排除（保留／移除與理由）：** 原本就是空的，維持「無」。本版沒有要排除的任務。

**略過（保留／移除與理由）：** 全部保留，共 11 筆：
- `62b367211db6` SA-060
- `3a81a6095e01` SA-118
- `5e1709f0f010` SA-104
- `515e2fc01471` SA-016
- `131fbce06222` SA-096
- `f96173efe2af` SA-202
- `ea49ffb9f98a` SA-117
- `4143413afab4` SA-100
- `6294e46f12c1` SA-084（只有筆記）
- `3fbdcc12088e` SA-221
- `385063ba2378` SA-039

理由：
- 這些都是為了凍結的 v0.8.0 而略過的 Redo 修正，用意是不讓它們被 cherry-pick 進 v0.8.0、v0.9.0 這兩條待正式線（例：ea49ffb 疊在 rc.12 上會衝突）。
- 開放線 v0.10.0 rc.1 直接從 main 切，`--plan-picks 0.10.0` 顯示「計畫略過不適用」，所以這些修正會自然進 v0.10.0，不需要移除。
- 等 v0.8.0、v0.9.0 都出正式版後，再一次清除略過欄。
- 本輪另外加了 `3fbdcc12088e`（SA-221 #462）與 `385063ba2378`（SA-039 #498）：它們被「含前版任務」撿進 v0.8.0 rc.14。PLAN OK 見下。

**本版目標任務：** 依優先序排列，交 lead 派工；SPRINT-FOCUS 結束前仍只從目標清單 A～D 取。

v0.8.0、v0.9.0 自己的收尾工作不算在本版：
- v0.8.0：D-070，以及 D-060 Redo（#514）的 backport。
- v0.9.0：D-076 載具。

1. 已合入 main、但沒進前兩條線的 Redo 修正：在 v0.10.0 rc 部署後重驗，不必再派 swe。
   - SA-221、SA-039、SA-060、SA-118、SA-104、SA-016、SA-096、SA-202、SA-117、SA-100。
   - 另外，切點之後才合入的 In Progress 任務（例：D-071 #512、D-067 #517）也在本版驗收。
2. High Redo 與解除 Blocked 的任務，對應 SPRINT-FOCUS 的 D：
   - SA-203（`/plan` 切換、狀態行顯示模式、camelCase `plansDirectory`）
   - SA-180（分類器 prompt、debug sink、session id）
   - SA-201、SA-200、SA-210、SA-217、D-020、D-023
   - REBRAND-oh-my-jet-1
   - SA-258（P1，今日解除 Blocked）
3. Medium，衝刺結束後派：
   - SA-310（`--json-schema` 對標 CC，含移除 validate_input）
   - D-075＋SA-311（hook 失敗不阻擋＋`onFailure: "block"`，兩項必須同一個 rc）
   - D-069（工具名對標 CC 的 PascalCase，小寫保留一版）
   - SA-073、SA-074（rc.11 重驗 FAIL）
   - SA-031（`--input-format`，SA-034／REQ-043／REQ-049 的前置）
   - SA-034（`--max-budget-usd`）
   - SA-027（`--disable-slash-commands`）、SA-030（system prompt 旗標）
4. Low，有空位再取：
   - D-068、D-072、D-073、D-074
   - SA-308（`--config` 印 deprecation）、SA-309（`--vscode-insiders` 印 deprecation）
   - SA-023、SA-024、SA-026、SA-033

註：今天登錄或改寫的列，有些寫「歸線 v0.9.0」，但 v0.9.0 已在 69ad4f6 凍結，之後才合入的實際上都落在 v0.10.0。以上清單已照實際線別列出；backlog 列不逐一改寫，以本 Reply 為準。

**PLAN OK 輸出（有改計畫時）：**
- `PLAN OK 略過 62b367211db6 3a81a6095e01 5e1709f0f010 515e2fc01471 131fbce06222 f96173efe2af ea49ffb9f98a 4143413afab4 6294e46f12c1 3fbdcc12088e 385063ba2378 0e98673f6`
  - 之後 `--plan-picks 0.8.0`：`PLAN-PICKS v0.8.0 picks=0 reverts=0 skipped=52（沒有新的相關變動，不出 rc）`
- `PLAN OK 0.10.0 排除 無 637b5cb4d`
  - `--plan-picks 0.10.0`：`任務：BOOT-3`、`計畫排除：無`、`picks=0（開放線 rc.1 從 main 切；計畫略過不適用）`

**規劃完成：** 2026-12-20
