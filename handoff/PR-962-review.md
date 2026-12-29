**Task ID:** PR-962-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-314 的 PR #962（swe 分支 `D-314-swe-20262594`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4bef21452ca73c0362a402bbd6085d17e846f82b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-962/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-314 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-314-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-962/PR.diff | 428／40 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-962/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-962/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4bef21452ca73c0362a402bbd6085d17e846f82b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-962-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4bef21452ca73c0362a402bbd6085d17e846f82b
**Review：** PASS

判定摘要：D-314（PR #962）將 plan 模式判定從僅在 `run_streaming` 呼叫，統一移至 `loop_/plan_gate.rs`，由 `gate_sync` 在 deny 規則之後、allow 規則與使用者詢問之前呼叫（deny→plan→詢問，避免「問了又不執行」）。plan mode 下 Write/Edit 一律回 `Cannot write to <路徑> while in plan mode.`，allow 規則不能略過；唯讀工具與唯讀 Bash 正常執行；非唯讀 Bash 依一般權限規則（互動詢問、`-p` 拒絕）；MCP 工具依 `readOnlyHint` 判定，未宣告或非布林視為非唯讀而擋下；唯本會話計畫檔（`<session_id>-<N>.md`，非符號連結、plansDirectory 內）與 scratchpad 可寫，寫入其他路徑一律拒絕。刪除了 `streaming.rs` 中重複的 plan 短路（`skipped_in_plan_mode`）；`prompt_answer` 在 plan mode 下不以 `--permission-prompts auto` 代替使用者核准（D-162）。新增 `d314_plan_mode`、`d314_plan_mode_mcp`、`d314_plan_mode_tui` 整合測試，並更新 `d313_subagent_mode`、`pre_tool_hook`、`protected_paths` 測試；根目錄與內層 `docs/usage.md` 計畫模式說明已同步更新（v0.12.0 起 D-314/D-162）。合併單所列 9 組回歸 CI 皆 QUICK PASS（run 52446327097～52448195214），module_lint OK 1261，baseline 未調高。

無可重現缺陷、無未達成的本 PR 驗收條件、無安全或資料遺失問題、無流程腳本會讀錯的文件內容（無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無備份暫存檔、無 crates/ 外 .rs）。

**備註：**
- docs/notes/swe/D-314.md 註明：互動核准、子代理、未宣告 readOnlyHint 三項未於 Claude Code 實測，依 pm／lead 裁決；文件與測試未標示「已實測」，符合規定。
- 根目錄 docs/usage.md 計畫模式段未出現 REQ-203 連結（連結已在 oh-my-moda/docs/usage.md；AC-203-08 文件條目已由內層文件滿足，不列為 FAIL）。
