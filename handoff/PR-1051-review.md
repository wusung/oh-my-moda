**Task ID:** PR-1051-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-098 的 PR #1051（swe 分支 `D-098-swe-20262712`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b0976829ac591a06ce564a13d9850396a8bc96b1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1051/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-098 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-098-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1051/PR.diff | 621／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1051/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1051/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b0976829ac591a06ce564a13d9850396a8bc96b1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1051-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b0976829ac591a06ce564a13d9850396a8bc96b1
**Review：** PASS

D-098（PR #1051，分支 D-098-swe-20262712）只做「McpEvents 列出事件」（第 1 張 PR；訂閱／核准／事件通知留給第 2、3 張 PR，帶 `event` 參數即回錯誤）。逐項對照 REQ-261：工具名稱 `McpEvents`（新檔 `tool/mcp/events.rs`，照 `ListMcpResourcesTool` 模式，`read_only_hint = true`）；列出時不帶 `event`、結果含 server、name、title／description、inputSchema、payloadSchema、缺欄位省略、不輸出 delivery／_meta；純 webhook 交付的事件不列出並寫 debug log；條件不符（無 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`、非互動會話、`-p` 與外掛命令、未宣告 `io.modelcontextprotocol/events` 或舊版連線）工具不出現且不送任何 `events/*` 請求；`permissions.deny: ["McpEvents"]` 可移除工具（已登記 tool_names.rs BUILTIN 與 tool_matcher.rs TOOLS）；列出時不詢問（`requires_permission = false`）；單一伺服器失敗仍列出其他伺服器，失敗者放入 `unavailable`（server、reason）。FR-261-08 相容：未宣告事件的伺服器不查詢 `events/list`、回空清單不報錯；顯式查詢不提供事件的伺服器回「MCP server '...' does not offer events」錯誤，並以測試鎖定。開關經 `mcp_events::enabled()`（D-097 既存；專案／本機層 env 忽略，只認行程環境變數與舊鍵 `mcpEventSubscriptions`）。CI（commit 80feb857c，含本 PR 最終程式碼）：oh-my-moda-cli `d098_` 5 項、oh-my-moda-mcp `d098_` 4 項、config `--lib` 1251 項、agent `--lib` 1432 項全綠；`d097_` 5 項、`sa305_` 17 項、`sa017_` 24 項迴歸綠。無與任務無關的改動、未碰 scripts／hooks、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證；所有 .rs 均在 crates/ 下會編譯。

**備註：**
- REQ-261 FR-261-04 引用 CC 說明原文「Lists the events that connected MCP servers offer and subscribes to one」；本工具說明僅涵蓋「列出」，「subscribes to one」語句於訂閱功能（第 2、3 張 PR）上線時一併補齊，不列為本 PR 缺陷。
- REQ-261 寫「放在 agent/src/tool/ 的單獨檔案、只在 tool/builtin.rs 登記」，本 repo 實際不存在 builtin.rs，McpEvents 沿用既有 `tool/mcp/` 架構（與 resources.rs 並列），並已依專案慣例登記於 `tool_names.rs` BUILTIN 與 `tool_matcher.rs` TOOLS；兩處缺一不可（permissions.deny 載入與 `--tools` 名單），本 PR 皆已補齊。
- FR-261-02 的「Code Mode 關閉」條件：McpSession 層無 Code Mode 狀態，本門檻以 `StartMode::Background`（互動會話）＋ 開關環境變數實作，`-p` 與外掛命令已透過 `Foreground` 模式排除；Code Mode 如需額外門檻，由後續單另行評估。
