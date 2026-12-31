**Task ID:** PR-1053-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-336 的 PR #1053（swe 分支 `D-336-swe-20262715`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fee4b61349338cf4a5c418fe789886ebd0dbe32b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-336 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-336-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/PR.diff | 441／88 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fee4b61349338cf4a5c418fe789886ebd0dbe32b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1053-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fee4b61349338cf4a5c418fe789886ebd0dbe32b
**Review：** PASS

判定：PR #1053（D-336-swe-20262715，head fee4b6134）全部 42 個檔案已逐條核對，全部屬 D-336「系統提示與工具說明：減少模型呼叫次數」範圍，與 `docs/requirements/sa/D-336-prompt-text.md` 定稿逐句一致（core_system_prompt、tool_usage_policy、git_pr_flow、environment_injection、code_conventions/prompt、subagent/builtin、agent、loop_/auto_compact；read/edit/write/bash/about/todo/agent/enter_plan_mode/exit_plan_mode/enter_worktree_tool/webfetch/sendmessage/grep/glob 的 description 與 input_schema）。送模型文字已移除所有 `(REQ-xxx)` 內部單號（程式註解保留，符合定稿規定）；`sections(is_subagent)` 子代理僅回 `tool_usage_policy()`，主會話再接空行與 `Conversation:`；`core_system_prompt` 已刪除「proactively suggest marking」(REQ-241) 整點並新增 `Working on a task:` 段落，各標題獨佔一行；`git_pr_flow` 改為「Git and pull requests:」並依 REQ-243 FR-243-03（PM 2026-12-20 裁決）只警告不硬攔 force push；`SUBAGENT_SUFFIX` 改為英文並保留首字空格；bash 說明新增 `(30 seconds by default)` 時間上限句，符合 REQ-320 FR-320-10（說明在會話中不變、不含路徑與版本）。對應單元測試與驗收腳本（agent、core_system_prompt、code_conventions/prompt、environment_injection、git_pr_flow、subagent/builtin、tool/bash/about、test_plan_mode、tool_usage_policy、d225_bash_shell、sa351_mcp_instructions/sa351_support、D-050、D-085、SA-095、SA-251、SA-253）皆已同步更新並與新文字對應。未見可重現缺陷、刪除既有行為、與任務無關改動、scripts/hooks 碰觸、備份暫存檔、巢狀重複目錄、crates/ 外 .rs 或憑證；checks.md 自動檢查列出的 crates/ 外檔案皆為 D-336 筆記與驗收腳本，不屬問題。d225 單一 CI 失敗已在 commit fee4b6134 以 `text.replace("(30 seconds by default)", "")` 扣除固定文字後再檢查是否含數字，與 handoff/D-336-verify-fail.md 根因一致，屬本任務測試修正，非產品行為變更。判 PASS，可供 platform 以腳本 merge commit 合併。

**備註：**
- 定稿文件寫 `crate::loop_::auto_compact_enabled()`，實作以 `pub(crate) use auto_compact::enabled;` 轉出，`tool_usage_policy.rs` 內呼叫 `crate::loop_::enabled()`；函數命名與定稿不符，無行為影響，建議下次修訂 D-336-prompt-text 時對齊。
- 本審查未自行執行 cargo build / cargo test（無 shell 權限），build／test／lint 依交接單由合併腳本另判；d225 修正仍須以 quick-test/GitHub CI 重跑 PASS 作為合併前條件。
