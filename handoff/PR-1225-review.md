**Task ID:** PR-1225-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-384 的 PR #1225（swe 分支 `SA-384-swe-20263024`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ec811c1988d16061c9a71646981fe6d91825bded
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1225/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-384 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1225/PR.diff | 543／66 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1225/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1225/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ec811c1988d16061c9a71646981fe6d91825bded`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1225-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ec811c1988d16061c9a71646981fe6d91825bded
**Review：** PASS

SA-384（PR #1225，PR-B：CI 測試修正）全部驗收條件 B1～B4 已達成：

- B1：`mcp list`/`get` 列出已安裝外掛附的 MCP 伺服器並標示來源 `plugin`，並在健康檢查前呼叫 `notify`（commands/mcp/list.rs:17-18、commands/mcp/get.rs:21-22）；`mcp remove` 對 `plugin:` 開頭名稱回覆改用 `plugin disable/uninstall`，並 `bail` 使退出碼非零（commands/mcp/remove.rs:36-43）。
- B2：`plugin validate` 複用 A1 的 `mcp::load` 規則（commands/plugin/validate.rs:27）；`Found` 訊息列出非零元件數量（commands/plugin/validate.rs:31-44）；直接指定清單檔時，僅 manifest 含 `mcpServers` 鍵才檢查伺服器表，無該鍵不誤判整個 manifest（commands/plugin/validate/mcp.rs:39-51，48-51），修正 d263 9 測試新失敗。
- B3：`plugin install`/`update` 安裝完成後告知 MCP 伺服器，`mcp_notified` 寫入 `true`（commands/plugin/install.rs:296、commands/plugin/update/git.rs:58）；`--json` 新增 `mcpServers`、`agents`、`commands` 三欄（commands/plugin/install.rs:30-36、194-206），d276／sa134 斷言已同步。
- `plugin_mcp::installed` 從登錄檔讀取已安裝外掛並呼叫同一個 `rows`；`--json` 的 `agents`/`commands` 經 `component_counts` 從 `unsupported::counts` 取得（crates/oh-my-moda-agent/src/plugin.rs:42-45）。

merge main 後的 2 個編譯錯誤（`McpServerEntry` 缺 `headers_helper` 欄位、`McpServer::new` 缺第 5 參數 `source`）已修正，`oh-my-moda-cli` 與 `oh-my-moda-agent` `cargo check` 均 PASS；QUICK PASS 三項測試（d276、sa134、sa384）皆 PASS。checks.md：無衝突標記、無備份／暫存檔、無 crates/ 以外的 .rs、無對 scripts／hooks／.claude／.github／AGENTS.md 的改動、無憑證。中途出現的 lint 失敗（install.rs `run` 單一函式超過 100 行）與 3 項測試新失敗，皆在後續 commit（拆分子函式、同步測試斷言、merge main 並修編譯）中修正，頭版 ec811c1988 為合併後狀態。

**備註：**
- validate.rs 目錄模式會呼叫兩次 `mcp::load`（`check_dir` 與 `mcp_count` 統計），略重複，不影響正確性；後續重構時可合併。
