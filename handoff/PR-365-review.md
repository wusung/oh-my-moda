**Task ID:** PR-365-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-110 的 PR #365（swe 分支 `SA-110-swe-20261789`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e286afb40414c4fad965cfe3f661eda9e4fe4672
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-110 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-110-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/PR.diff | 718／70 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e286afb40414c4fad965cfe3f661eda9e4fe4672`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-365-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e286afb40414c4fad965cfe3f661eda9e4fe4672
**Review：** FAIL

- SA-110｜實作缺陷｜AC-091-06 `--resume` 恢復含 active goal 的 session 須將 goal 還原並歸零計時，但本 PR diff（16 檔）中並無 session 持久化／還原 `GoalState` 的程式碼，僅新增 serde 欄位與 `#[serde(default)]`，未實作 resume 時 `started_at` 歸零，致驗收條件 AC-091-06 未滿足。

其餘 AC-091-01／02／03／04／05／07／08／09 與 REQ-091 FR／NFR 已在 diff 中正確實作（/goal 設定即立即開首回合、三態 verdict、狀態列僅 active 時顯示並達成後消失、連續 3 回合無 tool use 卡死停止並警告且 goal 保留、背景工作跳過評估並 30m→1h→2h→2h check-in 最多 3 次、disableAllHooks／allowManagedHooksOnly 閘、CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 停用 check-in 與自動重試、auth 失敗清除 goal 並印固定字串、評估走 OMMD_DEFAULT_HAIKU_MODEL 且輸入＋輸出 token 計量、評估不帶工具），無明顯正確性 bug、無與任務無關的改動、無備份暫存檔、無巢狀重複目錄、無憑證、未碰 scripts/hooks/.claude/.github/AGENTS.md。修正 AC-091-06 後可重送審查。
