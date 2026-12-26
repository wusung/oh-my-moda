**Task ID:** PR-852-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-292 的 PR #852（swe 分支 `D-292-swe-20262474`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 029df54f36f4bc289501ee000b20c6d20ef53618
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-852/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-292 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-292-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-852/PR.diff | 170／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-852/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-852/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `029df54f36f4bc289501ee000b20c6d20ef53618`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-852-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 029df54f36f4bc289501ee000b20c6d20ef53618
**Review：** PASS

D-292 的直接子代理路徑符合驗收條件。`tools_for_run` 同步父代理的 `McpSession`，`invoke()` 先 `offer_in` 再套 `tool_filter::apply`，類型白名單與 deny 規則仍生效。子代理的工具表含該 MCP 工具，核准提示可取得工具說明。不設定 `exec_agent.mcp` 雖偏離 lead 原裁決，但理由成立：`mcp_refresh` 會繞過白名單。兩處改寫的測試斷言與 lead 裁決一致。本次為靜態審查，未執行任何測試。

**備註：**
- 巢狀第二層子代理仍沒有 MCP 工具（深度上限 `MAX_NESTED_DEPTH` 為 2）。子代理的 `exec_agent.mcp` 是 `None`，其 `tools_for_run`（`tool/skill/binding.rs:42`）對自己的 `AgentTool` 同步 `None`，所以 `tool/agent.rs:303` 不執行。此行為與修正前相同，PR 說明未列出；建議另立任務，以獨立欄位向下傳遞父 session。傳遞時需一併決定白名單子代理的下層是否繼承限制。
- `--permission-prompt-tool` 在子代理內回 Deny（`loop_/prompt_answer.rs:167-168`）。此路徑現在也涵蓋子代理的 MCP 呼叫，屬拒絕側，PR 說明已揭露。
- 自訂類型的 `tools` 只做完整名稱比對（`subagent/tool_filter.rs:41-42`），`mcp__<server>` 這類 server 層級寫法不會放行任何工具。屬既有行為。
- `Agent::build_exec_agent`（`agent.rs:492`，forward 路徑）未接父代理 MCP，不在本單範圍。
