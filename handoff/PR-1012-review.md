**Task ID:** PR-1012-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-349 的 PR #1012（swe 分支 `SA-349-swe-20262660`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** afd0c85f9597e61d5152d1c9712a2ed8ecdbf4e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1012/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-349 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-349-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1012/PR.diff | 1004／56 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1012/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1012/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `afd0c85f9597e61d5152d1c9712a2ed8ecdbf4e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1012-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** afd0c85f9597e61d5152d1c9712a2ed8ecdbf4e6
**Review：** PASS

SA-349（PR #1012）實作 REQ-312「指示檔的 `@路徑` 匯入」，兩個 commit：匯入機制（`claude_md/imports/syntax.rs`、`imports.rs`、`claude_md.rs`、`claude_md_load.rs`、`agent.rs`、`context_command.rs`、`loop_/claude_md_reload.rs`、`config/trusted_rules.rs`）與 `--bare` 重複警告修正；文件：`docs/notes/swe/SA-349.md`、`docs/usage.md`；測試：agent 單元測試（syntax/imports/trusted_rules/context_command）與 cli 整合測試 `sa349_imports`。

核對結果：
- AC-312-01～06：原文保留、匯入為獨立區塊並緊接上層、語法邊界（行首/空白後、`\@`、程式碼、HTML 註解、連結網址排除）、相對路徑以匯入檔所在目錄為準、最多四層、以 canonicalize 後路徑跨層去重（含符號連結與循環）、匯入順序皆符合。
- AC-312-08：文字類型與 4 MiB 上限、FIFO/裝置不開啟（`O_NOFOLLOW|O_NONBLOCK` 後再 `is_file`）、含 NUL 與非 UTF-8 不載入，皆有單元測試。
- AC-312-09：`Read` deny 規則以原路徑與解析後路徑各比對一次，連結指向者同樣擋下。
- AC-312-10／11：專案層與 local 層外部匯入預設拒絕並印單行 stderr 警告（不含內容）；使用者層不受此限；`trustedExternalRules` 只採用使用者層與 managed，專案層設定無效；網路路徑 `/net`、`/Network` 一律不載入。
- AC-312-12：不存在僅寫 `[imports]` debug log、無讀取權限印單行警告且其他檔案照常。
- AC-312-13：`--bare`、`--safe-mode` 不匯入（`--bare` 警告修正已納入兩個呼叫端）；AC-312-07 規則檔與 safe mode 部分明確歸 SA-182／SA-334，不擋本 PR。
- AC-312-14：無 `@` 時 `find` 直接空回，注入內容與既有行為相同。

files.txt 列出的 18 個檔皆與任務相關；無 crates/ 外的 .rs、無備份／暫存檔、無衝突標記、無憑證、未碰 scripts／hooks／.claude／.github／AGENTS.md。所有改動函式的呼叫端（`load_injection`、`load_add_dirs`、`load_session_block`、`compute_context_report`）皆已同步更新；`imports.rs` 用到的 config API（`normalize::absolute`、`Roots::current`、`path_rules::evaluate`、`AccessKind::Read`、`FileAccess`、`RuleDecision::Deny`、`Settings` 欄位、`debug::log`、`render_layer`）簽名與現行程式碼相符。

**備註：**
- REQ-312「檔案類型」一節列「不明副檔名不載入」，但實作依 FR-312-05（註明 ommd 自訂）載入任意 UTF-8 且不含 NUL 的文字（已以 `only_text_files_are_loaded` 測試 `.unknown`），為設計取捨，與 FR 優先於表格摘要，不列為缺陷。
- 無法在此 tab 執行 cargo build/test；前述簽名與行為核對皆以靜態閱讀完成，merge-guard／build／test／lint 之最終合併判定由腳本另行執行。
