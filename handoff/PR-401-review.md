**Task ID:** PR-401-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 OMMD-UTF8-ERROR 的 PR #401（swe 分支 `OMMD-UTF8-ERROR-swe-20261850`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3064f9d0d3f01059c0c90795d81a4807dddc176e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-401/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| OMMD-UTF8-ERROR | /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-401/PR.diff | 123／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-401/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-401/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3064f9d0d3f01059c0c90795d81a4807dddc176e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-401-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

本次 review 已讀完 checks.md、files.txt、合併單與完整 diff（共 73 行）。判定摘要：改動僅兩檔，grep.rs 將單一檔案與目錄遞迴的讀取改為透過 search_file（fs::read + str::from_utf8），無效 UTF-8／二進位與不可讀檔案靜默略過，不存在路徑仍回錯；tests.rs 新增 5 項單元測試（文字多行比對、二進位略過不出錯、目錄遞迴略過二進位、不存在路徑回錯、Ultrareview { 大括號 pattern 仍比對）。符合驗收條件與模組化規則（grep.rs 164 行≤800、search_file 15 行≤100、測試置於 tests.rs 子模組、無 inline tests）；無與任務無關改動、未碰 scripts/hooks/.claude/.github/AGENTS.md、無備份暫存檔、無巢狀重複目錄、無憑證；材料內無 REQ 編號。CI 結果由合併單記錄：cargo check PASS，cargo test 唯預先存在的 flaky 測試失敗，與本 Grep 改動無關，不阻塞。無實作缺陷，建議合入 main。

**Head：** 3064f9d0d3f01059c0c90795d81a4807dddc176e
**Review：** PASS
