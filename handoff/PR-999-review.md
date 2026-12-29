**Task ID:** PR-999-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-202 的 PR #999（swe 分支 `D-202-swe-20262647`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b2d60cac8d966bbb70b24d98baee9a05506c59e9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-999/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-202 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-202-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-999/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-999/PR.part-01.diff | 1077／183 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-999/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-999/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b2d60cac8d966bbb70b24d98baee9a05506c59e9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-999-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b2d60cac8d966bbb70b24d98baee9a05506c59e9
**Review：** PASS

D-202（PR #999）：Stop hook 決策改為與 Claude Code 相同（REQ-004 FR-004-11～13、15、AC-004-09～12；OQ-2、OQ-3）。PR.part-00／01.diff 及 D-202-merge-platform.md 已全部讀完，並對照 REQ-004-hooks.md 逐條核對：

- `oh-my-moda-hooks/src/hook/stop.rs` 新增：執行全部 Stop hook 後才合併，`continue: false`/`stopReason` 優先於 `block`、exit 2、`additionalContext`；非 JSON 物件、欄位型別錯誤、大小寫不符（`BLOCK`、`continue: "false"`）整份輸出無效；`hookEventName` 不符只忽略該段 `additionalContext`，不影響同份輸出的 `block`；exit 2 的 stderr 與 stdout 的 `block` 理由合併；非 0/2 結束碼的合法 JSON 照採用；夾雜文字的 `block` 不採用並每個 hook 每個會話警告一次。`StopInput` 新增 `stop_hook_active`、`last_assistant_message`；輸出型別由 `StopDecision` 改為 `StopOutcome`，所有呼叫站與既有測試均已改寫（無殘存參考）。
- agent 端新增 `loop_/stop_hook.rs`（`finish_turn` 供 `run` 與 `run_streaming` 共用；連續上限 8 次、工具呼叫後歸零、`-p` 輸出規則；回饋與被捨棄的回答皆寫入會話紀錄）與 `system_reminder.rs`（標記轉義；`additionalContext` 以系統提醒送模型；超過 10,000 字元存檔並僅送開頭 2,000 字元預覽）。
- CLI `unchecked_action.rs` 新增 `print_text`：空回答不輸出、結尾已有換行不再補、json／stream-json 維持現行行為，符合 AC-004-12。
- docs/usage.md 新增「Stop hook 的決策」並修正兩個已知限制說明；docs/notes/swe/D-202.md 新增實作筆記。
- 新增測試：`hook/stop/tests.rs`、`hook/tests.rs`、`hook/timeout/tests.rs`、`http/response/tests.rs`、`http/tests.rs`、`stop_hook/tests.rs`、`system_reminder/tests.rs`、`d202_stop_hooks.rs`（398 列，涵蓋 AC-004-09 a1～a11 與 AC-004-12 各例）、`boot3_hooks.rs` a5 改為 cap=2。

未發現 FAIL 級缺陷：無邏輯錯誤、無對使用者輸入的 panic／unwrap、無吞掉的錯誤、無刪除既有行為、無與任務無關的改動、無 scripts／hooks/.claude/.github/AGENTS.md 變動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證。CI build／test／lint 由合併流程腳本另行判定，本審查未獨立查核 GitHub CI 結果，亦未以此作 FAIL 理由。

備註：
- `stop.rs`：exit 2 時將 stderr 理由插入 `reasons` 開頭、與 stdout 的 `block` 理由合併（舊行為僅取 stderr），屬設計取捨，`d202_stop_hooks.rs` a3 已覆蓋。
- `warnings` 的夾雜文字去重以處理程序單一 `Mutex` 記錄 (session_id, hook)，同一會話內同一 hook 僅警告一次，符合 OQ-2。
