**Task ID:** PR-1088-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-393 的 PR #1088（swe 分支 `SA-393-swe-20262761`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a703d9e28cbdc9ee5bfc44be72d90b145c2f3a8c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1088/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-393 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-393-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1088/PR.diff | 323／50 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1088/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1088/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a703d9e28cbdc9ee5bfc44be72d90b145c2f3a8c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1088-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a703d9e28cbdc9ee5bfc44be72d90b145c2f3a8c
**Review：** PASS

審查摘要：PR #1088（SA-393-swe-20262761，代理作為主會話時啟動內嵌 MCP 伺服器，第 2 張）。11 個檔案，323 新增／50 刪除，全部屬 SA-393；checks.md 自動檢查無例外（無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證）；commit 訊息皆為 [SA-393]。

REQ 與驗收條件對照（REQ-332，單一檔案，無重複號碼）：P8「以 `--agent` 作為主會話，啟動時連線」；FR-332-22 內嵌伺服器（同名時使用主會話、不啟動內嵌並警告；生命週期綁定會話）；FR-332-23 工具名稱比對。行為說明與 SA-393 合併單交接單一致。

逐項核對：
1. 啟動與關閉：`session_agent.rs` `join_mcp_servers` 在 `register_mcp_tools` 建立 `McpSession` 前，把主會話代理的內嵌伺服器併入 `config`（`tools.rs`：clone config 後呼叫，再傳入 `McpSession`）。內嵌伺服器與 `--mcp-config` 伺服器為同一 `McpSession`，會話結束時一起關閉。
2. 順序：`interactive.rs` 改為先套用 `--agent`／設定 `agent` 到主會話，再登記 MCP，與 `-p`（`commands/default.rs` 先 apply 後 `register_mcp_tools`）一致。
3. `tools` 不限制、但 `disallowedTools` 仍生效：`tool_filter.rs` 新增 `exempt`，`allows` 放行 `exempt` 前綴，deny 不變（FR-332-22）。僅主會話代理「自己的」伺服器登記 `exempt`；`--mcp-config` 伺服器不登記，照舊受 `tools` 限制。
4. 同名伺服器：`mcp_run.rs` `select` 跳過在主會話設定中的伺服器並 `warn_once`「與主會話的伺服器同名…」；使用主會話的，內嵌的不啟動（OQ-5 裁決已採用）。
5. 政策與核准：`--strict-mcp-config`、`--bare`、拒絕清單、資料夾信任透過既有 `McpSession` 邏輯照舊適用；呼叫工具仍需核准（`calls_still_need_approval` 斷言 0 次與 1 次呼叫）。
6. 子代理：主會話委派的子代理沿用這些伺服器，但受該代理自己的 `tools` 限制（子代理 `ToolFilter` 為預設值，不繼承 `exempt`；`delegated_agents_follow_their_own_tools`）。
7. 重建 `ToolFilter` 時保留 `exempt`：`session_agent.rs` `apply_to_agent` 與 `tool_filter.rs` `apply_with` 皆用 `.keeping()`，避免後續請求把 MCP 工具濾掉。
8. `ommd agent-prompt` / `ommd subagent create` 不啟動內嵌伺服器：不經主會話代理解析，`default_agent_type()` 為 None 時 `join_mcp_servers` 直接不作用。

測試：新增 `sa393_session_mcp.rs`（197 行，10 項：啟動/關閉、核准門檻、`tools` 與 `disallowedTools`、同名優先、設定 `agent`、policy/trust、未知 ref 僅警告、子代理、resume、互動模式併入）、`tool_filter/tests.rs` 2 項單元測試（`exempt` 忽略 `tools` 但不忽略 `disallowedTools`；名稱正規化）；`sa393_agent_mcp.rs` 僅將 Case/Server/PING 等改成 `pub(crate)` 供複用，無行為改動。swe 回報 CI `sa393_` 等 26 項 PASS；build／test／lint 之最終合併判定由推進器腳本另行，本審查不以「測試可能失敗」作為 FAIL 理由。

備註：
- `mcp_run.rs` 模組 doc comment 與 `select` 註解仍寫「只在 `run_subagent` 呼叫」，實際上 `select` 現也被主會話路徑呼叫；建議下一輪同步更新，文件層級問題，不列為缺陷。
- `docs/notes/swe/SA-393.md`「位置」欄可補充 `join_mcp_servers` 在 `register_mcp_tools` 中被呼叫的時機；實作本身正確。
- 測試斷言每則請求都重送完整工具清單（`tool_names` 對所有 requests 相等），與既有 `sa393_agent_mcp` 測試假設一致；CI 回報 PASS，不列為 FAIL。
