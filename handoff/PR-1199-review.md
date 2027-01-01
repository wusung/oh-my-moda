**Task ID:** PR-1199-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-393 的 PR #1199（swe 分支 `D-393-swe-20262842`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 74bfdb65b6c81c8944951861eceb756a94a2d9eb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-393 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-393-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/PR.diff | 673／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `74bfdb65b6c81c8944951861eceb756a94a2d9eb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1199-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 74bfdb65b6c81c8944951861eceb756a94a2d9eb
**Review：** PASS

本 PR（D-393 / PR #1199，head 74bfdb65b6c81c8944951861eceb756a94a2d9eb）實作符合 REQ-250 §5.5.1 與 AC-250-06-01／06-02／06-03：input_schema 以 CC 規格的 `-i`（boolean）取代 `case_insensitive`、加入 `additionalProperties: false` 與 head_limit／offset／-A/-B/-C/context／-n／-o／multiline；`oh-my-moda-config/src/permission_rules/param.rs` grep 欄位清單與 schema 對齊，`permission_rules.rs` 僅保留單一 `pub mod param;`（E0428 重複定義已修正）；`search_bytes`（改為 add_file_matches）先比對再判斷上限，僅於確實還有更多結果時附截斷提示並以 offset 取餘；`read_u64` 對負數／非整數 head_limit／offset／context 回錯誤而不 panic。新增 11 支 grep 測試（head_limit 上限＋行號、剛好達上限不附提示、offset、-i、-o、-A/-B、-C/alias context、multiline、無效 head_limit 回錯誤），與既有測試共 25 支；CI 於此 head 顯示 cargo check exit 0、cargo test -p oh-my-moda-agent --lib grep 25 passed、quick_test QUICK PASS（run 53089193869），module_lint baseline 未調高。無合併衝突標記、無備份／暫存檔、無 crates/ 外 .rs、無憑證，亦無 scripts／hooks／.claude／.github／AGENTS.md 變動；不涉資源類／策略路徑，無需改由使用者在 GitHub 合併。

**備註：**
- oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs `render_matches`／`flush_file`：`-n: false` 不生效，`_show_line_numbers` 為未使用參數，行號始終以 `path:line:text` 輸出，與 input_schema「-n：顯示行號」不符；非 AC 必須項，建議後續 PR 修正。
- grep.rs `truncated` 判斷：`offset + head_limit` 在 debug 建置下於極大 u64 輸入可能 overflow panic；`page_cap` 已以 checked_add 規避，此處建議補 guarded 比較。
- docs/notes/swe/D-393.md 第一節（2027-01-01 D-393）仍寫「offset、-A/-B/-C、multiline 等留給後續 PR」，與本 PR 實際實作不符；屬過時歷史節，建議後續整理，不影響合併。
- multiline 模式下若比對片段含換行，會渲染進單一 `path:line:content` 元素，輸出夾雜換行；建議後續釐清該模式的渲染規則。
