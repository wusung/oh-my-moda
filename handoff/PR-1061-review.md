**Task ID:** PR-1061-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-046 的 PR #1061（swe 分支 `D-046-swe-20262724`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c81bbfea318993f4ce21808fa9680596c70da6c3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1061/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-046 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-046-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1061/PR.diff | 391／103 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1061/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1061/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c81bbfea318993f4ce21808fa9680596c70da6c3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1061-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c81bbfea318993f4ce21808fa9680596c70da6c3
**Review：** PASS

摘要：D-046（PR #1061，head c81bbfea318993f4ce21808fa9680596c70da6c3）四筆 commit 與 PR.diff 一致。`--session-id`、`--continue`、`--resume` 取用會話皆先唯讀 `read_existing`，經 `require_task_match` fail-closed 檢查 task 與 cwd 推導的 task 是否相符，通過後才 `runs +1`、`last_used_unix` 更新並寫回；被拒絕的會話（exit 2）不留「最近使用」紀錄，session 檔內容不變。新建會話時寫入前以 `ensure_dir_700` 建立 0700 會話目錄，修復先前第一次使用目錄不存在即失敗（約 150 項測試失敗）的問題。`--name`/`--pr` 邏輯抽出為 `apply_name_and_pr`，行為未變；REQ-061 分叉行為僅移動註解，未改動。新增 `cli_session_store/tests.rs` 兩筆 lib 測試（read_existing 不突變；load_existing 會標記使用過）與整合測試 `d046_` 3 項並註冊於 `tests/it/main.rs`；CI 在 head c81bbfea3 上 d046_ 3 項（run 52894499960）、d047_ 4 項、d124_ 16 項皆 PASS。自動檢查：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑、無憑證；`docs/notes/swe/D-046.md` 為預期的 crates 外新增文件。D-046 本身無 REQ 編號，REQ-061 僅為被移動的註解，已以 Grep 確認。

備註：
- `--continue`／`--resume`／互動擇會等路徑，若所選 session 檔案已被外部刪除（most_recent_for_cwd 列出但 read_existing 回傳 None），行為從「提示並新建會話」改為 exit 1；僅屬外部檔案缺失的邊界情況，非可重複的實作缺陷，不列為 FAIL。
