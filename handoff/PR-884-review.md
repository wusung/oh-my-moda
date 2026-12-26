**Task ID:** PR-884-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-167 的 PR #884（swe 分支 `D-167-swe-20262510`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 29ebd6b820ba5680710ed58fd7cd72a15e95ef0d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-884/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-167 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-167-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-884/PR.diff | 221／27 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-884/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-884/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `29ebd6b820ba5680710ed58fd7cd72a15e95ef0d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-884-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 29ebd6b820ba5680710ed58fd7cd72a15e95ef0d
**Review：** PASS

D-167：`-p` 非 UTF-8 參數與 stdin 錯誤處理修正符合合併單全部驗收條件（AC-1～AC-4）。非 UTF-8 參數由 `args_os()` 收集，編碼錯誤印 `ommd: error: command-line argument is not valid UTF-8: …` 並 `exit(1)`，不再 panic（原 exit 101，不送請求）；非 UTF-8 stdin 經 `read_stdin_replay()`、`print_prompt_text()`、`resume_without_prompt()` 三處皆回報 `failed to read stdin as UTF-8: …` 並 `exit(1)`，不再誤報「--print requires a prompt」；合法 UTF-8 行為不變；空輸入仍 `exit 2` 印「--print requires a prompt」。新增 `argv_utf8.rs` 與 `tests/d167_print_invalid_utf8.rs`（4 測試：非 UTF-8 參數、非 UTF-8 stdin、合法 UTF-8、空輸入，皆通過）、`docs/notes/swe/D-167.md`；`scripts/module-baseline.json` 僅 `default.rs::run` 下修 254→248，未調高；`interactive.rs` 補 `use std::env;`，main.rs 移除同一匯入，無未使用匯入。未碰 handoff/、backlog、changelog；未使用 --amend／rebase／force push；無 crates/ 外 .rs、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。

備註：
- diff 註解中出現的 REQ-049 / REQ-010 為既有行為標註，此 PR 未變更其語意（replay 仍由 stdout 印回，session 解析不變），故無需另核新 REQ 驗收條件。
- 測試結果（4 passed）與 module-lint（MODULE-LINT OK 1105）來自合併單自陳；review tab 僅讀取資料，未自行重新編譯執行。
