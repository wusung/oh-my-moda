**Task ID:** PR-969-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-348 的 PR #969（swe 分支 `SA-348-swe-20262611`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 08e26e75a5779678b78de35a17d727deda44e964
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-969/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-348 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-969/PR.diff | 302／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-969/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-969/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `08e26e75a5779678b78de35a17d727deda44e964`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-969-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 08e26e75a5779678b78de35a17d727deda44e964
**Review：** PASS

SA-348（REQ-311 批次 4／FR-311-14）PR #969：Stop／SubagentStop 與外掛來源的 UserPromptSubmit，於 exit 2、stdout 空白、stderr 含 `No such file`/`can't open` 時印 `warning: Stop hook failed (...)` 並 `continue` 繼續下一個 hook（不擋下）；`PreToolUse` exit 2 仍一律擋下、`Interrupt` 行為不變。`HookOutcome::Exit2` 新增 `stdout: String` 欄位並由 `run_hook_command` 填入；所有 `Exit2` 比對點（run_stop、run_hook_command、decision::judge、interrupt、decision 測試）已同步更新，不會編譯失敗；新 `hook/missing_script.rs` 純函式與其 8 案單元測試，以及 CLI 整合測試 `sa348_missing_script.rs` t1–t7（外掛／設定檔 Stop 遺失只警告、對照組只擋一次、stdout 有文字仍擋、PreToolUse 擋下並回報 hook error、兩個 Stop hook 第一個遺失第二個仍執行），與 merge 平台單描述一致。docs/usage.md 與 docs/notes/swe/SA-348.md 做對應說明。全部改動在 crates/ 與 docs/，無 scripts／hooks／.claude/.github／AGENTS.md 變動、無備份暫存檔、無巢狀重複目錄、無憑證。

**備註：**
- `is_missing_script` 雖接受 `SubagentStop`、`UserPromptSubmit`，但 ommd 目前只執行 `Stop`（FR-311-12：目前僅 PreToolUse／Stop／Interrupt，其餘隨 REQ-309 開放），此為預先對齊 FR-311-14，非本 PR 缺口。
- docs/notes/swe/SA-348.md 批次 4 筆記寫「結束碼顯示 2」，實際 `run_stop` 判定為腳本遺失時 `continue`，`StopDecision::Allow` 後以正常結束碼結束（t1／t2 斷言 `code == Some(0)`）；警告訊息本身確會列印 hook exit code 2，屬文件說法較鬆散，不影響行為，不列為 FAIL。
