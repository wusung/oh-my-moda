**Task ID:** PR-1144-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-396 的 PR #1144（swe 分支 `SA-396-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e839bcb6ef22be3f85971fbc80d98d06f8b18fe7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-396 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-396-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-02.diff | 2396／304 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e839bcb6ef22be3f85971fbc80d98d06f8b18fe7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1144-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e839bcb6ef22be3f85971fbc80d98d06f8b18fe7
**Review：** PASS

PR #1144（SA-396，PR (a)）實作 REQ-335：輸入列游標移動與行內編輯，並將核准選單文字欄位改用共用 `oh-my-moda-ui/src/line_editor` 元件（REQ-316-21／22）。8 個 commit（eca0b4486 最新）訊息與 diff 一致；與 main 的三處衝突已依合併單說明保留雙方功能（main.rs 六模組註冊、ui Cargo.toml `unicode-segmentation`、lib.rs `line_editor` 與 `picker` 並存），module_lint OK；未改動 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、無巢狀重複目錄、無衝突標記。checks.md 列的 docs/notes/swe/SA-396.md 與 docs/usage.md 為本任務文件；usage.md:4899 的 "private-key" 非本 diff 所動（既有內容，不列為本 PR 問題）。合併單未列 REQ 編號，但實作逐條對應 REQ-335 FR-335-01～20 與 AC-335-01～20（刪除紀錄、Ctrl+_ 復原、中文斷詞歸 SA-398 PR (b)，符合 REQ-335「可分兩個 PR」說明），以及 REQ-316 選單欄位編輯。輸入列的 `↑` 取回排隊訊息僅在游標無法再上移時觸發（Fed::Up），符合 FR-335-05／AC-335-20；長貼上以 `Unit.full` 帶完整內容送出，不再以文字比對展開佔位符（FR-201-06／PR 描述第 2 點）。測試：sa396_{keys,rows,turn,field,paste}.rs 五支 e2e ＋ ui/cli 單元測試（caret_survives_the_byte_round_trip、forged_marks_are_harmless、caret_is_reversed、edits_at_the_caret 等）。CI：oh-my-moda-ui --lib 146 項、oh-my-moda-cli --lib 327 項通過；sa396_* quick_test 因 git safe.directory 權限被 cancel，非測試失敗（合併單已說明）。本環境不執行 cargo，最終編譯／測試以 GitHub CI 結果為準。

**備註：**
- menu/tests.rs `caret_is_reversed`：第 150、151 列期待值保留 `\x1b[7m \x1b[27m`（END_CARET），但同檔 `rows()` helper 會把該序列 strip 掉；靜態檢視這兩個 `assert_eq!` 與 helper 回傳值可能不符。本人無法在此環境執行 cargo，CI 對此測試的結果未在本單資料中確認，故不列為 FAIL。建議合併前再以 CI run 53195105947 或重新跑 `oh-my-moda-cli --lib` 確認；若測試確實失敗，屬測試檔本身缺陷，非實作缺陷。
