**Task ID:** PR-1240-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-195 的 PR #1240（swe 分支 `SA-195-swe-20263081`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f2628923cd31d147635df5304f5ab506416d3a0a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-195 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-195-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/PR.part-01.diff | 1279／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1240/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f2628923cd31d147635df5304f5ab506416d3a0a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1240-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f2628923cd31d147635df5304f5ab506416d3a0a
**Review：** PASS

SA-195 第 1 批（TaskCreate／TaskGet／TaskUpdate／TaskList 與持久化），head f2628923 共 15 commit，1279+/9- 行，僅動 crates/oh-my-moda-{agent,config,cli} 與 docs/usage.md、docs/notes/swe/SA-195.md，未觸碰 scripts／hooks／.claude／.github／AGENTS.md，無備份暫存檔、無巢狀重複目錄、無衝突標記、無實際憑證（docs/usage.md:4919 為 CLAUDE_CODE_CLIENT_KEY 環境變數說明，且此 PR 未動該行）。

先前審查的兩項缺陷已於本 head 修正：`create_task` 的 `next_id` 已移入 `with_lock` 內（task_store.rs:854-855，避免並行建立讀到同一 max id，符合 NFR-195-03）；`env_list_dir` 在 `ensure_dir` 前以 `safe_name` 驗證清單名稱（task_store.rs:699-702，拒絕 `../` 路徑遍歷）；`task_tools_found_by_name` 測試不再讀 `*_ENABLE_TASKS`（agent/tests.rs:141-144）。驗收條件 AC-195-03／04／06（compaction 攤平携帶 task 清單，carry.rs 與 loop_/compact_carry.rs 已加 `tasks` 欄位）／07（`CLAUDE_CODE_TASK_LIST_ID` 共享清單）／08（schema_version、tmp＋rename、flock／跨平台鎖）皆已實作，並有 lib 測試、agent 整合測試與 CLI 整合測試；本地 `quick_test.py check` QUICK PASS，CI `oh-my-moda-agent --lib task` 55 passed／0 failed（run 53279271988），故不以「測試會失敗」作 FAIL 理由。

**備註：**
- `task_update.rs:1000` `parse_status` 將未知 status 靜默視為 `deleted`；工具呼叫路徑會被 `input_schema` enum 擋下，直接呼叫 `update_task` 仍可能誤刪，建議後續收斂。
- `list_tasks` 遇不可解析的 `.json` 會靜默跳過而非回錯誤（NFR-195-02「損毀回錯誤」僅由 `read_task` 保證）。
- `head f2628923` 已包含先前 lead 審查六項與 review agent FAIL 的全部修正（四工具預設註冊、`ENABLE_TASKS=0` 只留 todowrite、`compact/carry` 攤平 task 清單、非 Unix 平台持久化鎖、cli sa195 整合測試），CI 綠燈；單中「暫緩合併：lead 審查不通過」係針對較早 head 的註記，現狀已無前述缺陷。
