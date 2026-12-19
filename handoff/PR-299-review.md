**Task ID:** PR-299-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-272 的 PR #299（swe 分支 `SA-272-swe-20261665`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 93fe235aecf7569e86f8df0d898962e4f76d3837
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-299/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-272 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-272-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-299/PR.diff | 515／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-299/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-299/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `93fe235aecf7569e86f8df0d898962e4f76d3837`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-299-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 93fe235aecf7569e86f8df0d898962e4f76d3837
**Review：** PASS

SA-272（PR #299）實作 MCP 工具參數級 deny/ask 規則（REQ-266，依賴 REQ-005／REQ-153），AC-266-01／AC-266-02 皆有對應測試覆蓋。核對結果：
1. `crates/oh-my-moda-config/src/permission_rules.rs` 新增 `mcp_full_tool_name`、`mcp_call_info`、`mcp_rule_matches`、`first_matching_mcp_rule`、`evaluate_mcp_rules`、`evaluate_mcp_for_tool_args`；格式 `mcp__<server>__<tool>(<param>:<pattern>)`，deny ＞ ask ＞ allow 優先序不變；非 `call_tool` 或欄位缺失回傳 `Unmatched`，不攔截非 `call_tool` 的 MCP 操作（如 `list_servers`）。
2. `crates/oh-my-moda-agent/src/loop_.rs` `permission_gate`：`tool_name == "mcp"` 時改用參數級規則評估，其餘工具維持既有 `evaluate_rules` 路徑；bare `mcp` 規則因 `check_rule` 視為未知工具而本來即不生效，無行為回歸；整層 `mcp__<server>__<tool>(**)/(*)` 規則仍命中，符合 NFR-266-01。
3. `decide()`：deny 於所有模式（含 BypassPermissions，FR-153-05）生效；ask 於 DontAsk／非互動下轉為 Deny，原因包含規則原文；互動 `User` 模式走既有 `NeedsPrompt` 提示，符合 AC-266-02。
4. 測試：`permission_rules/tests.rs` 新增 8 個單元測試；`loop_/mcp_permission.rs` 新增 4 個整合測試（deny 阻擋、BypassPermissions 下 deny 仍生效、參數不符放行、ask 非互動預設拒絕、非 call_tool 不攔截）。
5. `checks.md` 自動檢查無異常：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略路徑、無憑證。

無明顯正確性 bug、無刪除既有行為、無與任務無關的改動、無憑證，無需求待釐清。建議合入 main。
