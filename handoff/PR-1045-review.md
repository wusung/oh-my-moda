**Task ID:** PR-1045-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-333 的 PR #1045（swe 分支 `D-333-swe-20262701`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1664a5c7786ef987d54874c9c46c5fbf0bc12a5e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1045/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-333 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-333-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1045/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1045/PR.part-01.diff | 1771／90 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1045/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1045/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1664a5c7786ef987d54874c9c46c5fbf0bc12a5e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1045-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1664a5c7786ef987d54874c9c46c5fbf0bc12a5e
**Review：** PASS

審查摘要：D-333（PR #1045）實作 HTTP MCP 伺服器的 MCP 2026-07-28 支援，對應 REQ-261 FR-261-09 Batch 2。全部 31 個檔、1771 個新增／90 個刪除行的 diff 已逐一讀完；改動限於 `crates/oh-my-moda-mcp`（HTTP transport、era、param_headers、mirror、push/listen 及其測試）與 `crates/oh-my-moda-cli` 的 MCP 測試，文件為 `docs/usage.md` 與新增 `docs/notes/swe/D-333.md`。與驗收條件相符：連線先送 `server/discover`，非新版伺服器退回 `initialize`；新版請求帶 `_meta` 與 `MCP-Protocol-Version: 2026-07-28`、`Mcp-Method`/`Mcp-Name`、不使用 session 與 GET、回應中斷不接續；`x-mcp-header` 參數轉 `Mcp-Param-*` 標頭，不合規格的工具移除並寫 debug log；伺服器回 `-32020` 時重新列出工具後重試一次；`tools.listChanged` 以 `subscriptions/listen` 訂閱；設定的 `headers` 不得覆寫 `Mcp-Method`/`Mcp-Name`/`Mcp-Param-*`。stdio 與既有舊版伺服器行為不變（Batch 1 stdio 由 D-307 完成，本單不碰 HTTP 外的行為）。另一併修正 `ommd respawn` 在伺服器先於 ommd 結束時重複啟動的問題（`era.rs` 結束訊號前等 300 ms）。

未現可重現缺陷、未刪除既有行為、無與任務無關改動、無 scripts／hooks／.claude／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 外的 .rs、無憑證、無合併衝突標記。CI：PR 說明列出的 mcp lib、mcp 整合測試與 CLI d114_/d307_/d145_/mcp/d333_ 各組皆 PASS（2d391431e 與 2c89a7ec9，head 的前序提交），不以「測試會失敗」作為 FAIL 理由。

備註：
- PR 說明與 docs/notes/swe/D-333.md 已說明未做項目：`events/*` 與 `notifications/events/*` 屬 D-098，本單不做；CLI `-p` 端到端僅驗證工具呼叫（`subscriptions/listen` 由 crate 級 `d333_subscriptions` 涵蓋）。非本 PR 缺陷，列為審查備註。
- `client.rs` `is_header_mismatch` 同時比對 `RpcError` 與 `HttpStatus` 的 `code == -32020`：`HttpStatus` 欄位為 `status` 與 `code`，兩種伺服器回應形式皆可觸發 `-32020` 重試，屬防禦性寫法，未影響判定。
- `era.rs` 擷取出的 `incompatible()` 與 `probe_timeout()` 由 stdio 與 HTTP 共用，與既有 `detect_stdio` 行為一致。
