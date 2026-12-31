**Task ID:** PR-1065-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-080 的 PR #1065（swe 分支 `D-080-swe-20262732`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0b6a68dd6a94db53d619dc8974cde48d8410f5a6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-080 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/PR.diff | 267／58 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0b6a68dd6a94db53d619dc8974cde48d8410f5a6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1065-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0b6a68dd6a94db53d619dc8974cde48d8410f5a6
**Review：** FAIL
- D-080｜實作缺陷｜`oh-my-moda-cli/src/commands/mcp/session_load/tests.rs` 第 43、79、90、102、110 列的 `approve_project` 呼叫仍沿用改前簽章（7 引數、回傳 `BTreeMap`，並以 `.is_empty()`/`.keys()`/`.len()` 使用），改後為 8 引數並回傳 `(BTreeMap<String, McpServerConfig>, McpRefusals, Vec<String>)`（`oh-my-moda-cli/src/commands/mcp/session_load.rs:446-501`）。`cargo check --tests -p oh-my-moda-cli` / `cargo test -p oh-my-moda-cli` 無法編譯，即交辦單 files.txt 所記「CLI 編譯不過」；與 files.txt 頂端 lead 退回註記相同，尚未修正。
- D-080｜實作缺陷｜`oh-my-moda-cli/src/commands/mcp/session_load.rs` 的 `load_scoped`：`deniedMcpServers` 命中的伺服器由 `servers.remove(&name)` 改為僅 `refusals.insert(...) + continue`（PR.diff `session_load.rs` 拒絕分支 hunk）。迴圈順序 user→project→local，文件註明同名優先序 local > project > user；local 層被政策隱藏的同名伺服器不再移除較早寫入的 user／project 同名條目，`check_server` 會在 `self.config` 找到條目而直接載入，被 `deniedMcpServers` 隱藏的伺服器仍可被呼叫，違反 `session_load.rs` 第 11 列（`deniedMcpServers` 對所有 scope 生效，被隱藏者不進工具允許清單）與 REQ-115 FR-115-03。重現：local `mcpServers.x` 命中 `serverCommand` 拒絕規則，user scope 同名 x 不命中 → 預期 x 被封鎖，實際 x 的工具仍可被模型呼叫。

備註：
- PR 本地自測「6 項全 PASS」僅指 `cargo test -p oh-my-moda-agent --test it mcp_session`；因上述編譯錯誤，CLI 整合測試未獲驗證。
- `mcp_session_test.rs` 新增 `check_server_distinguishes_refusal_reasons` 已涵蓋四種訊息（被政策拒絕／被停用／未核准／真的未設定）；`RefusalReason` 與 `McpRefusals` 均為 pub，各呼叫站點（app.rs、default.rs、dispatch.rs、plugin/mod.rs、interactive.rs、tools.rs、setup.rs、d184、d292、mcp_session_test）簽章已同步。
- `oh-my-moda-agent` lib 測試既成編譯錯誤（`cli_session_store::SessionRecord` 缺 `agent_provider`）PR 說明已註明，與本改動無關，不計入本判定。
- `docs/notes/swe/D-080.md` 為新增 swe 筆記，與任務相關；無衝突標記、備份／暫存檔、巢狀重複目錄（見 checks.md）。
