**Task ID:** PR-1070-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-090 的 PR #1070（swe 分支 `D-090-swe-20262744`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6d8a93b73a39cac9b8f208787debd77a25cdd2cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1070/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-090 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-090-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1070/PR.diff | 339／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1070/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1070/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6d8a93b73a39cac9b8f208787debd77a25cdd2cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1070-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6d8a93b73a39cac9b8f208787debd77a25cdd2cf
**Review：** PASS

任務 D-090（PR #1070）判定：PASS，缺陷為零，未列任何 FAIL 條目。

## 判定依據

**1. 需求與驗收條件對照（REQ-076 / FR-076-05，D-090 PR 說明）**
- `/statusline <多字描述>`：取 `parts[1..]` 全文寫入設定；`delete|clear|remove` 僅單字時視為子命令，其餘一律當作完整描述，符合 Claude Code 行為與本單變更摘要第 1 點。
- `cost.total_lines_added`/`total_lines_removed`：Edit/Write 結果新增 `lines_added`/`lines_removed`；payload `count_history` 依 `tool_call_id` 將 `ToolResult` 歸屬到該輪 `edit`/`write` 呼叫並累計；非 edit/write 工具與 `is_error` 結果不計入；`build_payload` 以 `snap.total_lines_added/removed` 取代固定 0。對應 REQ-076「現況」註記由 D-090 處理的 `cost.total_lines_*` 固定為 0。
- 未動 `cost.total_cost_usd`/`total_api_duration_ms`（歸 D-081），與本單「未變更」聲明及 REQ-076 FR-076-08（`cost.*` 維持會話累計）一致。

**2. 正確性**
- 所有 diff 上下文已與 main 現有原始碼逐字對齊（slash_commands.rs、edit.rs、write.rs、payload.rs、payload/tests.rs）；無遺失既有行為、無與任務無關的改動、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無憑證。
- 無使用者輸入觸發的 panic／unwrap；`parts.get(1)` 安全存取；`serde_json` 解析失敗以 `unwrap_or(0)` 略過；`count_lines` 空字串為 0、尾端換行不額外計一行，行為已文件化。

**3. 測試與規範**
- 新增單元測試 8 項：slash_commands/tests.rs 4、edit/tests.rs 1、write/tests.rs 2、payload/tests.rs 1；測試結構與 `HistoryEntry`/`HistoryToolCall` 實際欄位對應；測試與實作檔分離（`src/*/tests.rs`），符合模組化規則。
- module_lint：swe 自報 `MODULE-LINT OK 1577`、baseline 未調高；變更後最大檔 slash_commands.rs 約 760～770 行，低於 800 行上限。
- 本會話受環境限制未自行執行 cargo；swe 自報 `cargo check --tests` 與全部單元測試通過，CI build/test/lint 由腳本另行判定，本審查不以「測試可能失敗」作為 FAIL 理由。

**備註：**
- `count_history` 的 `pending_tool` 於每一筆 `Assistant` 記錄重設，僅保留該輪最新的 `tool_calls`；假設譯錄為嚴格的 assistant→ToolResult 交替。緊接在純文字 Assistant 之後的孤立 `ToolResult` 不會被累計，屬設計取捨，非缺陷。
- write.rs 原檔無檔尾換行，本單維持不補齊，純格式問題，不影響編譯。
- 建議 platform 合併前以既有 pipeline 的 `cargo test` 與 `module_lint` 作為最終門檻（swe 已自報通過）。
