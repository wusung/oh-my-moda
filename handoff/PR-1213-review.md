**Task ID:** PR-1213-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-069 的 PR #1213（swe 分支 `SA-069-swe-20262901`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d3aa8fef52d06241a745a728bc5191e93e76ad7d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-069 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/PR.diff | 383／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1213/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d3aa8fef52d06241a745a728bc5191e93e76ad7d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1213-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d3aa8fef52d06241a745a728bc5191e93e76ad7d
**Review：** PASS

SA-069（PR #1213，head d3aa8fef52）已全讀：合併單、checks.md、files.txt、PR.diff，以及 worktree 中 purge.rs、notes.rs、sa069_purge_no_data.rs 與 sa344/sa089 相關測試皆已核對。

判定要點：
- `run_purge_path`（purge.rs）：`all_items.is_empty() && notes.background_running.is_empty()` 時以 stderr 印 `No ommd project data found for <絕對路徑> under <data_dir>.`，僅在 `notes.has_remaining()` 為真時呼叫 `print_remaining()`，再 `exit(1)`；完全無資料時 stdout 保持空，符合 AC-069-05、FR-069-06。有執行中背景工作時走 `println!` + `print_remaining()` + `return`，維持 exit 0 現行行為。
- `--all` 分支未動，全無資料維持 exit 0（PM 裁決）。
- 採用 `memory_dir::project_key_for` 並移除本地重複定義；`discover_all_projects` 新增 `old_project_key_for` 回退，兩函式均存在於 tool/memory_dir.rs。與 main 的衝突已以 `git merge main` 解決，未採 main 的 `path does not exist` + stdout 輸出分支，AC-069-05 行為保留。
- 新增 sa069_purge_no_data.rs（已依字母序登記 main.rs）：涵蓋路徑不存在、存在但無資料（-y/--dry-run/-i）、目錄已刪但條目在（AC-069-19）、無 cwd 會話對照、有 cwd 會話刪除（exit 0）、running 背景工作（exit 0）；每案斷言結束碼、stderr 訊息、stdout 為空、snapshot 前後不變。
- 既有斷言已依規格改：sa344_purge_entries:63,201、sa344_purge_background:179、sa089_purge_sessions:213,386-389、sa344_purge_tool_results:72-80、SA-089.sh:79 均改為 code(1) 並比對新訊息，保留 `Kept N` 檢查。
- checks.md：無重複巢狀目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 異動、無 handoff/ 異動（merge-guard 合規）。
- 驗證：合併單註明 `cargo check -p oh-my-moda-cli --tests` QUICK PASS；CI run 53154891396 的 65 項 purge 相關測試全過（含 sa069 4 項、sa089、sa344 四檔）。

**備註：**
- CI run 53145805607 `sa305_mcp_tools::ac07_tools_list_is_bounded_by_mcp_timeout` 失敗屬 SA-305 範圍（MCP tools/list 計時），與本次 purge 變更無因果，本 PR 未動，不列為 FAIL；重推後再次失敗由 SA-305 負責方 triage（合併單已註明）。
- docs/usage.md:4867「備份仍含已移除的條目，可能有金鑰」為既有文件內容，非本 PR 新增，亦非憑證本身，不列為問題。
- sa069_purge_no_data.rs 註解說「路徑編碼規則與 purge.rs::project_key_for 一致」，實際測試用簡化編碼；≤200 字元路徑與 memory_dir 版結果相同，不影響判定（文件小錯，不列為 FAIL）。
