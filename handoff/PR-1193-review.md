**Task ID:** PR-1193-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-384 的 PR #1193（swe 分支 `D-384-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2d42ee422c6ae77615a4e1f0adf7f17a0ae5e54c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-384 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-384-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/PR.diff | 401／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2d42ee422c6ae77615a4e1f0adf7f17a0ae5e54c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1193-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2d42ee422c6ae77615a4e1f0adf7f17a0ae5e54c
**Review：** PASS

D-384（PR #1193，head 2d42ee422c6ae77615a4e1f0adf7f17a0ae5e54c）：14 檔 +401/-21，與 files.txt 列表一致；未改 scripts／hooks／.claude／.github／AGENTS.md；無衝突標記、無備份暫存檔、無巢狀重複目錄、未新增憑證。

判定要點：
- 互動 plan mode 下 write/edit 改為先詢問使用者：plan_gate.rs 新增 can_ask（非 headless、stdin 為 TTY、非遠端、prompts ≠ Deny → PlanWrite::Ask；`-p` 或遠端 → Refuse，一律拒絕不寫入，含受保護路徑）；tool_permission.rs 在 plan_write == Ask 時將 Allow／HookAllow 轉為 NeedsPrompt（allow 規則與 PreToolUse allow 仍要詢問，不能代替使用者），deny 規則先於 plan 判定維持優先。主會話寫自己的計畫檔不詢問（is_own_plan_file 豁免保留），子代理寫主會話計畫檔失去豁免而要詢問（own_file 加 !self.is_subagent）。符合 REQ-203 FR-203-01 與 PM 2027-01-01 對 AC-203-01-c/e 的裁決（互動詢問、`-p` 拒絕、allow 不能略過）。
- 測試：d384_plan_write_asks.rs 新檔 12 測試，涵蓋 ask/拒絕/有無 allow 規則/deny 優先/子代理/主會話計畫檔/受保護路徑/permission-prompts 旗標/遠端控制/-p 帶核准工具/hook allow；d313/d314/sa203/d176 改動僅調整等待與回答邏輯，測試數未變。AC 計數與主分支實測一致：d384_ 12、d313_ 7、d314_ 18（跨 d314_plan_mode_tui.rs、d314_plan_mode.rs、d314_plan_mode_mcp.rs）、sa203_ 4；d176 先前的 4 項 CI 失敗發生於較舊 head（2ff5d69563、6d89887c27），現 head 已以 wait_ask 同時等文字行與「❯ 1. Yes」選單並以 Ctrl+D 答拒絕修正，PR 說明註記本頭 5 項 QUICK PASS。
- 文件：docs/notes/swe/D-384.md 新增 swe 筆記；docs/usage.md 說明改為互動詢問、`-p` 與遠端控制一律拒絕。

**備註：**
- 本審查 tab 權限僅允許 Read/Grep/Glob/Edit，未在本機執行 cargo test/cargo build；編譯正確與測試通過由 CI/merge-guard 腳本另判。上述符號（on_prompt_permission、PermissionPrompts、permissions.headless、local_approver）與所有 diff 上下文已對照主分支原始碼逐字確認，可乾淨套用。
- checks.md 列出的 docs/usage.md:4845 private-key 為既有文件內容，本 diff 未觸及該行，不算新增憑證，不列為 FAIL。
- D-384-verify-fail.md 所記 CI FAIL 為本分支較舊 head 的歷史紀錄，不影響本 head 判定。
