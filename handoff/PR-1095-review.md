**Task ID:** PR-1095-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-127 的 PR #1095（swe 分支 `SA-127-swe-20262773`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9c1d263acd8bb2197f4d6d05d863c2b1d2829e29
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-127 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-127-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/PR.diff | 521／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9c1d263acd8bb2197f4d6d05d863c2b1d2829e29`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1095-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9c1d263acd8bb2197f4d6d05d863c2b1d2829e29
**Review：** PASS

SA-127：PR #1095（head 9c1d263acd8bb2197f4d6d05d863c2b1d2829e29，521 新增／21 刪除，10 檔）符合合併單驗收條件與 REQ-118（managed settings hooks 載入失敗警告）：
- `drop_invalid` 改為逐事件 `clean_event`，只移除無法載入的群組／hook，同事件的其他群組與其他事件的 hook 不受影響（AC-118-01／03、FR-118-01／06）。
- 錯誤以 `hooks.<事件>.<群組>.hooks.<索引>.<欄位>` 格式逐行回報，並由 managed 設定載入流程加上設定檔完整路徑；訊息不帶命令、參數或環境變數值（AC-118-02／04、NFR-153-06；單元測試以哨兵字串驗證不洩漏）。
- PreToolUse 失敗時移除同檔 `permissions` 並標記 fail-closed（`-p` 拒絕工具呼叫）；Stop 與其他事件不影響 `permissions`（`drop_invalid` guard 與 `hook_on_failure` 單元測試 `bad_hook_drops_permissions_only_for_pre_tool_use`）。
- 找不到執行檔／不可執行僅於啟動時經 `hook_shape::missing_programs` 警告，hook 照常載入，不改變執行時行為（e2e `a_missing_program_is_reported_at_startup`；警告不中止啟動，符合 FR-118-06）。
- 端到端測試 `sa127_hook_load_warnings.rs` 已登記於 `tests/it/main.rs`（`sa124` 與 `sa130` 之間），覆蓋 managed 與 user 層，並驗證互動模式警告只出現一次。
- 文件：`docs/usage.md` 增「無法載入的 hook」一節；`docs/notes/swe/SA-127.md` 新增 swe 筆記。

備註：
- 本審查僅讀；`cargo build`／`test`／`lint` 的 PASS/FAIL 由 CI 腳本於相同 head 另行判定，本單不替代。靜態檢視未見新編譯風險：`std::path::absolute`、`let` chain、`is_none_or` 均為既有程式碼已用語法。
- 自動檢查列出 `docs/usage.md:4668` 的「私密鑰匙」規則命中，係既存內容，且不在本 PR 改動 hunks（本改動於 3507-3513），非本任務缺陷，不列為 FAIL。
- `docs/notes/swe/SA-127.md` 為 swe 筆記，不記錄測試結果，符合合併單說明。
