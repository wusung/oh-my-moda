**Task ID:** PR-1213-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-069 的 PR #1213（swe 分支 `SA-069-swe-20262901`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d5d3a65b18c6d66279ea33ca0f5eafe7a9d6e72b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-069 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/PR.diff | 361／26 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d5d3a65b18c6d66279ea33ca0f5eafe7a9d6e72b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1213-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d5d3a65b18c6d66279ea33ca0f5eafe7a9d6e72b
**Review：** PASS

SA-069（PR #1213，swe 分支 SA-069-swe-20262901）判定 PASS。`ommd purge <path>` 查無 project data 時以結束碼 1 結束，訊息 `No ommd project data found for <絕對路徑> under <資料目錄>.` 印於 stderr、stdout 為空，符合 REQ-069 AC-069-05；`--all` 全無資料維持 exit 0（PM 裁決）；執行中背景工作維持現行 exit 0；專案目錄已刪除但 ~/.claude.json 仍有條目時仍以 exit 0 清除條目與 transcripts（AC-069-19）。

核對：
- REQ-069-purge-command.md：AC-069-05（訊息格式、stderr 與空 stdout、exit 1；`--all <path> -y` 互斥非零）、FR-069-06（絕對路徑解析、缺失路徑仍清除條目）、AC-069-19（已刪除資料夾路徑 exit 0 並清除條目）均有對應，PR 說明已逐條列出。
- 程式碼：commands/purge.rs:162-170 改為 `all_items.is_empty() && 背景工作無執行中` → stderr 訊息 + exit(1)，僅 `has_remaining()` 為真時呼叫 `print_remaining()`（完全無資料時 stdout 保持空）；commands/purge/notes.rs 新增 `has_remaining()`。
- 測試：新增 tests/it/sa069_purge_no_data.rs 並註冊於 main.rs（字母序）；sa089_purge_sessions.rs、sa344_purge_background.rs、sa344_purge_entries.rs、sa344_purge_tool_results.rs、tests/it/purge.rs、tests/acceptance/SA-089.sh 既有斷言已改為 code(1) 與新訊息；quick test run 53154891396：65 passed, 0 failed。
- 檢查清單：handoff/ 相對 merge-base 無異動；無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 異動；docs/usage.md 僅記錄「備份可能含金鑰」的說明文字，非實際憑證。
- CI 未過項目 sa305 ac07 與本次 purge 變更無因果，PR 說明已註明未做原因，歸 SA-305 負責方 triage；不列為本 PR FAIL。

**備註：**
- `all_items.is_empty()` 且 `has_remaining()` 為真時（例如保留其他專案的會話/日誌），exit(1) 前會以 `println!` 列印保留清單，stdout 非空；此為設計取捨，保留清單案例之測試斷言採 stdout+stderr 合併。AC-069-05「stdout 為空」僅約束「完全無資料」案例，sa069_purge_no_data.rs 已分別對 nonexistent 與 exists-but-no-data 斷言 stdout 為空。
