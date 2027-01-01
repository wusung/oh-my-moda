**Task ID:** PR-1216-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-361 的 PR #1216（swe 分支 `SA-361-swe-20262985`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8353cd199eadf0f3b95e3d11c2322b5402d371ed
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-361 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-361-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/PR.diff | 421／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8353cd199eadf0f3b95e3d11c2322b5402d371ed`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1216-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8353cd199eadf0f3b95e3d11c2322b5402d371ed
**Review：** PASS

判定摘要：PR #1216（SA-361-swe-20262985，head 8353cd199e）為 SA-361 Commit 1 範圍：McpServerEntry／McpServerConfig／StoredEntry 新增 `headers_helper: Option<String>` 並向 `StoredEntry` 傳遞；新增 `McpSource`（User/Local/Project/Flag/Agent/Plugin）與 `McpServer::new` 第 5 參數、`source()` 存取子；全部呼叫點（health/get/list/session_load/from_plugin/inline/from_file 及對應測試）已更新；新增 `headers_helper` 執行器（sh -c、stdin 關閉、10 秒逾時 killpg 整程序群組、stdout 64 KB 上限、stderr 捨棄）與 `merge_headers`（同名標頭 helper 為準、不分大小寫、Host/Content-Length 等保留字不被覆寫、mcp-param-* 亦不覆寫）；新增 12 個單元測試。docs/notes/swe/SA-361.md 為撰寫的 swe 筆記。

核對結果：
- REQ-396 Commit 1 驗收條件（欄位、source()、執行器、merge_headers、12 測試）：皆符合。
- `Scope` 僅 Local/User/Project，match 穿透；`McpServerConfig` 與 `StoredEntry` 直接量皆用 `..Default::default()` 或 serde 反序列化，無遺漏欄位編譯風險；`McpServer::new` 全庫 6 處呼叫點皆在 diff 內並已更新。
- handoff/ 無變更（Commit 2 已還原 SA-361-lead.md），merge-guard 條件已解除；branch 僅含 crates/ 與 docs/notes/；無巢狀重複目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 變更、憑證。
- CI/merge-guard 由平台腳本另判；PR 記錄註明 cargo test --tests 編譯通過、headers_helper 12 測試／config 1351 測試／cli mcp 61 測試通過、module_lint MODULE-LINT OK，本審查不以此列 FAIL。

備註：
- `McpServerEntry.headers_helper` 僅 `#[serde(default)]`：欄位缺失或非字串時之「忽略並警告一次」尚未實作，依合併單與 REQ-396 該警告留待 Commit 2，非本 PR 缺陷。
- 執行器與 merge_headers 尚未接入連線生命週期（健檢尚未呼叫 helper、401/403 重送等），依 SA-361-lead.md 分批規劃，屬 Commit 2 範圍，非本 PR 缺陷。
