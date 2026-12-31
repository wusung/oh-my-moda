**Task ID:** PR-1065-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-080 的 PR #1065（swe 分支 `D-080-swe-20262732`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5449344744b39d932d4e8efa46b864ce242b31b4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-080 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/PR.diff | 588／57 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5449344744b39d932d4e8efa46b864ce242b31b4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1065-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5449344744b39d932d4e8efa46b864ce242b31b4
**Review：** PASS

摘要：D-080（PR #1065，head 5449344744b39d932d4e8efa46b864ce242b31b4）依拒絕原因區分專案 MCP server 的 tool_result 訊息（未核准／被停用／被政策拒絕／真的未設定），不再一律回「未設定；pass --mcp-config」。全單 16 個改動檔皆為任務相關（docs/notes/swe/D-080.md 新增 swe 筆記；其餘在 crates/ 內），無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑、無憑證，與 checks.md 一致。

實作核對：`McpSession::check_server` 新增 `RefusalReason`（Denied／Disabled／Unapproved）與 `McpRefusals`，四類訊息分別含「blocked by policy … deniedMcpServers」、「is disabled (disabledMcpjsonServers)」、「is not approved … /mcp … enabledMcpjsonServers」，真的未設定者保留 `--mcp-config` 提示，嚴格模式訊息恢復原寫法；`Disabled` 訊息不再提互動核准。`session_load`／`resolve_mcp_config` 在啟動期算出 refusals，`deniedMcpServers` 命中伺服器同時執行 `servers.remove(&name)` 與記 Denied（所有 scope 生效，不落入允許清單，符合 REQ-115 FR-115-03），回傳前以 `refusals.retain` 排除已載入伺服器。`register_mcp_tools` 將 `mcp_refusals` 傳入 `McpSession`，全部改簽章的呼叫站點已同步（app.rs、default.rs、dispatch.rs、plugin/mod.rs、interactive.rs、tools.rs、setup.rs、d184_approval_prompt、d292_subagent_mcp_test、mcp_session_test、session_load tests），無遺漏站點導致編譯問題。新增測試 `check_server_distinguishes_refusal_reasons` 與 CLI 整合測試 `d080_mcp_refusals`（四種訊息；serverCommand 僅擋命令相符的 local 伺服器，使用者層同名不同 command 不受影響），並依字母序註冊 `tests/it/main.rs`。

先前 head 0b6a68dd6 的兩項 FAIL（session_load/tests.rs `approve_project` 未同步新簽章致 CLI 編譯不過；`load_scoped` denied 分支僅 insert refusals 不移除條目，致 local 層被政策伺服器仍可載入）於本 head 已修正。`oh-my-moda-agent` lib 測試既成編譯錯誤（`cli_session_store::SessionRecord` 缺 `agent_provider`，PR #1063 修正）與本改動無關，不計入本判定。

備註：
- 本 head CI 尚未回傳綠燈：lead 執行 `/tmp/lead-080/run.sh`（GitHub run 52891595463）於 `check oh-my-moda-agent` 因 runner git 設定檔鎖定權限問題中斷取消；4 組 `quick_test.py test` 與 PR 重推尚未執行。屬環境問題，非程式碼缺陷，不以此 FAIL；建議合併後依 PR 說明補貼 run 編號與實際輸出。
- `docs/usage.md` 未隨行為變更更新；swe 筆註明該檔未記錄舊 `tool_result` 訊息，視為可不改。
- 本判定僅就程式碼 diff 與驗收條件；CI build／test／lint 與 merge-guard 的最終判定由腳本另行執行。
