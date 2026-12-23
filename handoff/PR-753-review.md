**Task ID:** PR-753-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 REFAC-003 的 PR #753（swe 分支 `REFAC-003-swe-20262363`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 02b6abe5e53d01f58829ddf9296b9fd6804a9665
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-753/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| REFAC-003 | /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-003-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-753/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-753/PR.part-01.diff | 1133／1014 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-753/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-753/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `02b6abe5e53d01f58829ddf9296b9fd6804a9665`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-753-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 02b6abe5e53d01f58829ddf9296b9fd6804a9665
**Review：** PASS

摘要：REFAC-003 為純搬移。讀完兩份 diff，逐段比對 `settings.rs` 刪除段與 11 個新檔的新增段，函式本體、註解、serde 屬性與警告字串一致，差異只有 `mod`／`use`、`pub(super)` 可見度、檔頭說明與拆開 `impl Settings` 所需的外殼。原本對外的 `pub` 與 `pub(crate)` 項目都在 `settings.rs` 重新匯出，沒有放寬成 `pub`。

`settings.rs` 為 305 行，新檔最大 198 行，符合 500 行目標；多開的 `claude_env.rs`、`keybindings_settings.rs`、`merge.rs` 在派工單允許範圍內且有說明。`scripts/module-baseline.json` 只有下修與刪除，`loop_.rs` 的新值 1097 與實際行數相符；其他 `scripts/` 檔與測試檔未改。本任務沒有對應的 REQ。

審查限制：本 tab 只讀，未執行編譯與測試；L1～L5 的數字取自 swe 回報。完整測試是在併入 main 之前的樹上跑的，併入後的結果以 CI 為準。

非阻擋事項（搬移前即存在，swe 已在派工單 Reply 回報）：`parse_tools_value` 以逗號或空白直接切 `tools` 字串，未處理括號，與 `deserialize_tools` 的行為不同；是否另開單由 lead 決定。
