**Task ID:** PR-555-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-084 的 PR #555（swe 分支 `D-084-swe-20262110`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6771276376da4f590caa05c08d56ca108476361a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-555/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-084 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-555/PR.diff | 101／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-555/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-555/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6771276376da4f590caa05c08d56ca108476361a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-555-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6771276376da4f590caa05c08d56ca108476361a
**Review：** PASS

摘要：D-084 的修正正確且最小化。`tool/agent.rs` `invoke` 在 `exec_agent.set_default_agent_type(Some(subagent_type))` 之前賦值 `exec_agent.subagent_manager = self.subagent_manager.clone()`，使 `--agents` 指定的自訂類型能在 `exec_agent` 的 `subagent_manager` 中被查到，不再觸發 `set_default_agent_type` 的「找不到類型，落回 default」分支與 stderr fallback 警告；自訂 agent 的 `tools` 限制亦透過共用 `subagent_manager` 生效。欄位為 `pub`（agent.rs:33），`AgentTool` 與 `Agent` 同屬一個 crate 可直接存取；`clone()` 為 Arc 複製，無額外開銷。測試方面，新增兩個 stub 測試：一個經 `AgentTool.invoke` 全流程驗證 subagent system prompt 含自訂 prompt（修正前該路徑會落回 default 而失敗），一個驗證 `set_default_agent_type` 保留自訂類型不落回 default。匯入與呼叫簽名均與現有定義相符（`ModaModel::new(String, Option<String>)`、`load_agent_types_from_json(&str, bool)`、`get_agent_type(&str)`）。101 增／0 刪，無刪除既有行為、無與任務無關的改動、未觸碰 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無 crates/ 外的 .rs、無憑證，與自動檢查列表一致。筆記：`agent.rs:474` `build_exec_agent`（REQ-071 轉發路徑）同樣建立未共用 subagent_manager 的 `exec_agent`，屬既有程式且不在 D-084 變更範圍內，不列為本 PR 缺陷，可由後續任務獨立處理。
