**Task ID:** PR-337-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-110 的 PR #337（swe 分支 `SA-110-swe-20261735`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9292b3434e2398ff056b9b9183f030e9ee70f994
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-110 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-110-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/PR.diff | 542／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9292b3434e2398ff056b9b9183f030e9ee70f994`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-337-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9292b3434e2398ff056b9b9183f030e9ee70f994
**Review：** PASS

SA-110（PR #337）判定為 PASS。本次僅修兩個缺陷，並已依 REQ-091 正確實作：(1) FR-091-02，每回合結束將「條件＋完整對話」（過往歷史＋本輪使用者輸入＋本輪助手輸出 answer，無 history_recorder 時回退為本輪雙向對話）送評估模型，並以 `goal::format_conversation` 組裝；(2) FR-091-01，`set_goal` 對超過 4,000 字元條件回傳 `GoalSetResult::TooLong` 而非誤判為 `Empty`，介面層印出明確的「too long」訊息。現有 `/goal` 查詢、clear 與別名、Met/Impossible 清除並記錄 outcome、評估失敗不誤判為 Impossible（NFR-091-04）等現有行為均保留。靜態檢查確認引用名稱與型別皆正確（`pub use agent::Agent`、`pub mod goal`、`pub mod render`、`pub goal`/`pub model` 欄位、`Model::generate`、`Generation.usage.output_tokens`、`HistoryRecorder::snapshot`）。自動檢查項目皆清：無 crates/ 外 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源/策略路徑、無憑證；`docs/notes/swe/SA-110.md` 為預期的 swe 說明文件。新增 `goal/tests.rs` 9 個測試，符合 AC「goal::tests 9/9」。

未在此 PR 實作（merge單已註明屬其他任務，不列為本 PR 缺陷）：FR-091-07 背景工作閘、FR-091-08 卡死保護、FR-091-09 錯誤分類／「Goal cleared after an unrecoverable error」訊息、FR-091-10 check-in 環境變、FR-091-11 resume 還原、FR-091-13 disableAllHooks 閘。建議由 merge-guard 腳本完成 cargo check / cargo test / module_lint 判定後再合併 main。
