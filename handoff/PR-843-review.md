**Task ID:** PR-843-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-383 的 PR #843（swe 分支 `SA-383-swe-20262454`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 715136c55be1b7a8acf134bdfe63c6b57c201d4f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-383 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-383-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/PR.diff | 291／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `715136c55be1b7a8acf134bdfe63c6b57c201d4f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-843-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 715136c55be1b7a8acf134bdfe63c6b57c201d4f
**Review：** FAIL
- SA-383｜實作缺陷｜未達 FR-333-01「含有 ommd 尚未載入的元件（…輸出風格等）時，載入與安裝都警告一次，列出元件種類與數量」，兩處：(1) 外掛輸出風格實際未載入卻排除在警告外：plugin/unsupported.rs:2 稱已由 config 載入，但 load_output_styles 唯一的正式呼叫點 agent.rs:271 傳入的 plugin_dirs 是 &[]；輸入「技能＋output-styles/terse.md」的外掛執行 plugin install 或 --plugin-dir → 沒有任何警告，terse 也選不到；只有 output-styles 的外掛則因 present()（unsupported.rs:28）安裝成功且完全無提示。應在 counts()（unsupported.rs:14-23）列入輸出風格與數量，並修正模組註解與單元測試 output_styles_are_loaded_not_listed_but_count_as_present。(2) 命令數量錯誤：unsupported.rs:60 的 Some(_) => 1 把物件格式一律算 1；輸入 manifest "commands":{"about":{"content":"a"},"status":{"content":"b"}}（REQ-333 G7）→ 警告顯示 commands 1，應為 commands 2。

摘要：FR-333-02 的安裝與驗證路徑（discover、discover_loadable、validate_optional_skills）經讀碼核對符合；安裝時的單行警告經 load_plugin_dir 輸出。本次僅讀碼審查，未執行測試。

**備註：**
- manifest 的 mcpServers 指向 .mcpb／.dxt 時，read_inside 解析 JSON 失敗，不計數也不警告；REQ-333 FR-333-03 寫明這類檔案依 FR-333-01 警告，建議本次一併補上。
- .mcp.json 不是有效 JSON 且外掛沒有其他元件時，回報 no plugins found；M7 的提示屬第 1 批。
- manifest commands 為陣列且項目是目錄時，每個目錄只算 1 個，數量可能少於實際 .md 檔數。
- 整合測試未涵蓋 AC-333-02 的 --plugin-dir 路徑。
- plugin.rs 的 discover_any 簽名超過 rustfmt 預設行寬（若 CI 檢查格式，由腳本判定）。
