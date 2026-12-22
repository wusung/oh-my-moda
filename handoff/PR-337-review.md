**Task ID:** PR-337-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-110 的 PR #337（swe 分支 `SA-110-swe-20261735`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 871a19c090acf9094150a0f479d981286097435e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-110 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-110-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/PR.diff | 546／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-337/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `871a19c090acf9094150a0f479d981286097435e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-337-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 871a19c090acf9094150a0f479d981286097435e
**Review：** PASS

判定摘要：PR #337（head 871a19c09，分支 SA-110-swe-20261735）三個已退回問題皆修正，並符合合併單驗收條件與 REQ-091 本次範圍（FR-091-01／FR-091-02、NFR-091-04），未發現明顯正確性缺陷、既有行為刪除、與任務無關改動、scripts/hooks/.claude/.github/AGENTS.md 變更、備份暫存檔、巢狀重複目錄、crates/ 外 .rs 或憑證。

逐項核對：FR-091-02，`handle_input_line` 在助手輸出結束後即評估，傳入「條件＋完整對話」（history_recorder snapshot），無 recorder 時回退為本輪 `使用者：{input}\n助手：{answer}`；評估器僅從對話判斷且不呼叫工具，呼叫失敗時保留 goal 並回錯誤，不誤判為 Impossible（NFR-091-04）。FR-091-01，`set_goal` 空條件回傳 Empty、超過 4,000 字元回傳 TooLong，新設定取代舊設定；介面層分別印「Goal condition must not be empty.」「Goal condition too long (max 4000 characters).」。CI lint，worktree 內 `interactive.rs` 為 799 行（≤ AGENTS.md FILE_MAX 800），消除 module_lint 新違規；`goal::tests` 9 個測試皆在 `goal/tests.rs` 內。

Wiring 核對：agent.rs 新增 `goal` 欄位與初始化；lib.rs 註冊 `pub mod goal`；slash_commands.rs 增加 `/goal` 說明；goal_command.rs 為介面層（顯示／設定／清除，別名 stop/off/reset/none/cancel）；interactive.rs 將 `repl_bottom_prompt` 遷移至 goal_command，行為不變。靜態型別核對：`HistoryEntry::{User,Assistant,ToolResult}`、`HistoryToolCall::{id,name,arguments}`、`HistoryRecorder::snapshot()`、`Agent.model`（`Arc<dyn Model>`）、`Agent.history_recorder` 與呼叫端一致。

註：cargo check / cargo test --workspace / module_lint 之執行與最終 PASS/FAIL 由 CI 與 merge-guard 腳本另行判定；本單唯讀，未執行建置與測試。
