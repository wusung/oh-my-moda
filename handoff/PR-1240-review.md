**Task ID:** PR-1240-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-195 的 PR #1240（swe 分支 `SA-195-swe-20263081`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7950fda5f5c0c06bec85748fd46954f1605f06f2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-195 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-195-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/PR.part-01.diff | 1309／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7950fda5f5c0c06bec85748fd46954f1605f06f2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1240-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7950fda5f5c0c06bec85748fd46954f1605f06f2
**Review：** PASS

SA-195（PR #1240，head 7950fda5f5c0c06bec85748fd46954f1605f06f2）：四項 Task 工具（TaskCreate／TaskGet／TaskUpdate／TaskList）與持久化第 1 批已完整實作，並將既有斷言同步到新預設工具集。逐項核對驗收條件：
- AC-195-01／02：`default_task_tools()` 未設 `*_ENABLE_TASKS=0` 時以四項 Task 工具取代 `todowrite`，設 `=0` 時只保留 `todowrite`；agent 端（sa195_task_tools 兩測試）與 cli 端（sa017 golden 清單、d084 ALL_TOOLS）皆已覆蓋。
- AC-195-03／04：`task_store` 在 `with_lock` 內併鎖 `next_id` 與寫入（NFR-195-03 id 單調不重複）；`TaskUpdate` 容錯修復 `id`/`task_id` 與 `active_form`/`activeForm`。
- AC-195-05：`get_tools_by_names` 新增四工具名匹配臂（--tools／settings.tools 路徑），並提為 `pub(crate)` 供 `tool_filter` 與測試呼叫。
- AC-195-06：`carry::Live` 新增 `tasks` 欄位，`compact_carry` 從 `task_store` 讀取並寫入壓縮輸出；資料持久化於 `~/.ommd/tasks/<name>`，compaction 不遺失。
- AC-195-07：`env_list_dir()` 先經 `safe_name` 驗證再建路徑，`OMD_TASK_LIST_ID`／`CLAUDE_CODE_TASK_LIST_ID` 指定共享清單。
- AC-195-08：四工具 `requires_permission() = false`；deny 規則由既有 `builtin_fully_denied` 機制處理，不復活。
- 自動檢查無例外：無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變動；`docs/usage.md:4926` 被標記為「private-key」僅為 `CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 環境變數說明文，非實際憑證，且不在本 PR 改動行（本 PR 改動 1644–1648、3707–3708 行）。
- 本機驗證（同 head，任務單所記）：`oh-my-moda-agent --lib task` 55 passed 0 failed、`d063_session_binding` 5/0、`config hook_matchers_know_every_builtin_tool` 1/0、`cli d084_subagent_tools` 11/0、`sa017 l8_no_flags` 2/0、`cli sa195_` 2/0，皆 QUICK PASS。

**備註：**
- `agent/tests.rs` `task_tools_found_by_name` 建立了未使用的 `model` 變數，僅產生編譯警告，不影響結果，可順手移除。
- REQ-195-03 模型預設名單閘門與 FR-195-05 TUI `Ctrl+T`（AC-195-09）未納入本批（OQ-1 已由 lead 裁決預設全開；TUI 劃入後續里程碑），不列為本 PR 缺陷。
