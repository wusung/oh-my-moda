**Task ID:** PR-965-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-359 的 PR #965（swe 分支 `SA-359-swe-20262600`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c623056435dc725e942bdf8d0df40c4a9c2bfe65
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-965/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-359 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-965/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-965/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-965/PR.part-02.diff | 1892／167 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-965/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-965/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c623056435dc725e942bdf8d0df40c4a9c2bfe65`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-965-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c623056435dc725e942bdf8d0df40c4a9c2bfe65
**Review：** PASS

SA-359（PR #965，單一任務）：唯讀審查，未發現實作缺陷，亦未列入需求待釐清。背景連線（startup.rs）、首次連線重試與探索重試（retry.rs、pool.rs、paging.rs、http.rs）對應 REQ-319 FR-319-18／19／20、NFR-319-01／02／04；`system_text()`/`refresh_system_message()` 使晚到伺服器的工具與 instructions 從下一個模型請求起產生；資源工具未連上即回錯（resources.rs ensure_connected）；結束不等背景連線且子行程不殘留（child_registry dup2、MpSession::Drop abort）。AC-319-15／16 與 2a 說明的全部測試皆已於 PR 補上，並與 SA-359-merge-platform.md 所列 CI 各組（sa359_mcp_ 39、d198_ 26、sa210_ 26、agent --lib subagent 71、d292_ 2、mcp crate 82、sa351_ 13、sa305_ 17，皆 0 failed）相符。未改動 scripts／hooks／AGENTS.md，無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證，與任務範圍相符。

**備註：**
- oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/catalog.rs 新增 `use std::sync::{Arc, Mutex};`，改寫後兩者皆未用到，僅編譯警告（本 repo 未設 deny(warnings)），不影響合併；建議併同清理。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/instructions.rs 移除 publish_instructions／mcp_instructions 後，`use crate::Agent;` 與 `use oh_my_moda_config::debug;` 未用到，同上為警告而非缺陷。
- docs/usage.md 說「stdio 啟動失敗不重試」，但 pool/retry 對 stdio 連線失敗也套用 Startup 重試（Cause::Connect）；行為較文件寬鬆，非實作缺陷，列為文件與程式碼微出入。
- 驗收條件中的 CI 執行結果來自 handoff/SA-359-merge-platform.md；本審查為唯讀，未獨立重新執行 CI。
