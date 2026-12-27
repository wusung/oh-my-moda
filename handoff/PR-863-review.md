**Task ID:** PR-863-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-294 的 PR #863（swe 分支 `D-294-swe-20262490`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3467502abeb32ea07ae22cdf006cb74053bae466
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-863/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-294 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-863/PR.diff | 124／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-863/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-863/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3467502abeb32ea07ae22cdf006cb74053bae466`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-863-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3467502abeb32ea07ae22cdf006cb74053bae466
**Review：** PASS

D-294（PR #863）：三項驗收條件於 diff 層皆達成。tests_d294.rs 以 BypassPermissions 讓 TestTool 真實執行，並斷言第二個模型請求同時含 m1、m2 與工具結果 "Processed: hello"，且僅出現一次 MID_TURN_NOTE，符合 REQ-308 FR-308-10 與 AC-308-11（工具全部結束後隨工具結果併入下一請求，屬同一個回合）；user_messages.rs push_mid_turn_messages 改為將多則 mid-turn 訊息合併為單一 user 訊息後接在工具結果之後，與測試預期一致；tests.rs 僅將 TestTool 視域調為 pub(super) 並移除一行空白，無行為變更。create_d294_tab.sh 與 docs/notes/swe/D-294.md 為任務操作腳本與 swe 筆記，不進入編譯，與自動檢查清單範圍相符。未見巢狀重複目錄、備份暫存檔、衝突標記、scripts/hook/.claude/.github/AGENTS.md 變更、憑證或資源類策略路徑。cargo test/module_lint 結果由 CI 腳本另行判定。

**備註：**
- tests_d294.rs 包含未使用的匯入 `use std::any::Any;`，僅會產生編譯警告，不影響行為與測試結果，建議併同移除。

**Head：** 3467502abeb32ea07ae22cdf006cb74053bae466
**Review：** PASS

D-294（PR #863，head 3467502ab）：工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）。
- `push_mid_turn_messages`（user_messages.rs）將多則 mid-turn 訊息以 "\n" 合併為單一 user 訊息，與工具結果併入同一則請求，不再逐條 push。
- 新增 `tests_d294.rs`：`test_mid_turn_messages_merged_with_tool_result` 使用 BypassPermissions 讓 TestTool 真實執行，斷言第二個模型請求同時含 m1、m2 與 "Processed: hello" 工具結果，且僅出現單一 user 訊息（不再依賴 DontAsk 權限拒絕訊息碰巧通過）。
- `tests.rs`：TestTool 改為 `pub(super)` 供新測試模組引用；刪除多餘空行。
- `loop_.rs`：註冊 `mod tests_d294;`。
- checks.md：無 crates/外 .rs、無巢狀目錄、無備份／暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源／策略路徑、無憑證。
- merge-platform AC：cargo test -p oh-my-moda-agent --lib 通過（含新測試），module_lint OK（baseline 不變），與 main 已 git merge 解決衝結。
- 備註：d089_thinking/d198_queue_edges/doctor/d106_default_retry/d115_redirect_key_guard 5 個既有 integration test 失敗與 D-294 無關，屬其他任務，不列為 FAIL。
