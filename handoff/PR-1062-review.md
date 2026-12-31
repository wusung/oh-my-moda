**Task ID:** PR-1062-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-047 的 PR #1062（swe 分支 `D-047-swe-20262727`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ac6881a6419b14e4998e609629d9f925d1d43a5e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1062/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-047 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-047-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1062/PR.diff | 257／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1062/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1062/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ac6881a6419b14e4998e609629d9f925d1d43a5e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1062-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ac6881a6419b14e4998e609629d9f925d1d43a5e
**Review：** PASS

判定摘要：D-047 僅加測試，不改實作。session_task.rs 內建 inline 單元測試（31 行，已超 30 行上限）改為 `#[cfg(test)] mod tests;`，測試（cwd_task、compatible、validate）內容一致搬至 session_task/tests.rs，無行為異動。cli 整合測試 d047_session_task.rs 新增 4 項 fail-closed 驗證（--session-id / --resume <uuid> 跨任務 exit 2 並含 "does not match"／"refusing cross-task session reuse"；--resume <name> 跨任務 exit 2 並含 "invalid session id format"；--continue 跨任務 exit 1 並含 "no recent session to continue"），每項皆有同任務對照，隔離 HOME／OMMD_SESSIONS_DIR／cwd、流量走本機 echo mock、使用偽憑證；main.rs 依字母序註冊 mod d047_session_task。docs/notes/swe/D-047.md 填做法與測試結果，屬任務相關文件，且為 .rs 以外檔案不會被編譯。自動檢查：無重複巢狀目錄、無備份／暫存檔、無衝突標記、未碰 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證；module_lint MODULE-LINT OK 1558，baseline 未調高；CI run 52880711612 QUICK PASS，4 passed / 0 failed，測試清單與 main 相同。未發現可重現缺陷、未達成驗收條件、安全或資料遺失問題。

備註：
- PR 記錄與 diff 中未引用 REQ 編號（測試註解僅提及 D-027 黑箱 5b/5c/5d/5e），故未進行 REQ 對照；D-027 AC 對照由平台端另行判定。
- resume_name_cross_task_exits_2 斷言為 "invalid session id format"，與 D-047.md 測試結果欄位一致；行為以實際輸出為準，該測試已在 CI 通過。

**沿用判定：** 舊 head ac6881a6419b14e4998e609629d9f925d1d43a5e 的 PASS 沿用於新 head 4745c705a1ad8f374523a44d825a4bc76fea7f25（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
