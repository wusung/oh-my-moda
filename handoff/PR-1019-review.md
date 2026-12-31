**Task ID:** PR-1019-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-034 的 PR #1019（swe 分支 `SA-034-swe-20262669`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2268e5f5d8e4b1148126a9b949be78db2520eaa5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1019/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-034 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-034-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1019/PR.diff | 209／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1019/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1019/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2268e5f5d8e4b1148126a9b949be78db2520eaa5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1019-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2268e5f5d8e4b1148126a9b949be78db2520eaa5
**Review：** PASS

SA-034 第 2 批（PR #1019）：接回會話時 `total_cost_usd`/`modelUsage` 累計先前花費。核對符合 REQ-034 FR-034-07 與 AC-034-14：`run_budget::check()`（run_budget.rs:260-265）僅以本次執行的 `run` 用量與上限比較，先前花費不計入本次上限；`models()`（run_budget.rs:316-318）以整段會話 `session` 用量計價，`-p` 結果的 `total_cost_usd` 含接回之前執行。cli/tests/it/sa034_max_budget.rs 新增 `resumed_sessions_add_earlier_spend_to_the_total_only` 逐條覆 AC-034-14（上限 3、每次花費 2，`--continue` 兩次皆 success、總額 2/4/6），並覆分支沿用、新會話歸零、上限超出。`--fork-session` 經 `copy_conversation_lines` 攜帶 `request_usage` 行（compaction.rs:97）並由 `bind_session` 攜入 `active.requests`（session_helpers.rs:165），兩端隨後分別累計，符合合併單「分支沿用原會話花費；之後兩邊各自累計」。子代理、自動壓縮、互動模式回合透過共用 `run_budget::record` 同時更新 `run`/`session` 並寫 `request_usage` 紀錄檔行（run_budget.rs:299-307）；`--max-budget-usd` 與 `usage` 仍只看本次執行。文件（docs/notes/swe/SA-034.md、docs/usage.md）已同步，含自行解析紀錄檔的程式請略過不認得 `type` 的提示；新增 history/request_usage/tests 與 run_budget/tests 單元測試。未改動 scripts／hooks／.claude/.github/AGENTS.md，無巢狀重複目錄、備份暫存檔、衝突標記或憑證（與 checks.md/files.txt 一致）。組建與 CI 判定（build/test/lint/merge-guard）由平台腳本另行判定，本審查不以「測試可能失敗」推測為 FAIL；如 CI 回報編譯或測試失敗，以 CI 結果為準退回修正。

**備註：**
- `bind_session` 的 `carry(earlier)` 需在 `configure` 之後呼叫才會載入先前花費：main.rs:126 的 args 套用早於 commands/default.rs:240 的 attach_history，順序正確；若平台日後調整呼叫順序，請同步檢查。
- `copy_conversation_lines` 僅複製 `request_usage::parse` 成功（含 `usage` 欄位）的行，損毀或缺欄位的 `request_usage` 行在讀取時皆被略過，不影響加總正確性。
