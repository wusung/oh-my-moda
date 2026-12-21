**Task ID:** PR-578-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-081 的 PR #578（swe 分支 `D-081-swe-20262145`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ae175ccfda55ac649e9e4f185af8e6767c1ae4b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-081 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/PR.diff | 292／192 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ae175ccfda55ac649e9e4f185af8e6767c1ae4b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-578-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ae175ccfda55ac649e9e4f185af8e6767c1ae4b3
**Review：** FAIL
- D-081｜需求待釐清｜statusLine context_window_size 仍維持固定 128000（ASSUMED_CONTEXT_WINDOW，statusline.rs:62 未動），未達 AC「context_window_size 依模型實際上限而非固定 128000」；codebase 雖有 model_limits 資料來源，但為非同步網路抓取，未接入 snapshot_payload 的同步路徑，需 lead/PM 釐清是否納入本任務或另排 follow-up。

其餘 AC 項目皆符合：usage／cost／stats 以 assistant 行 API usage 加總、缺 usage 時退回估算並標示「（部分為本地估算）」；breakdown 已同步；statusLine payload cost.total_cost_usd 與 stream-json result total_cost_usd 填實（transcript API usage＋modelPricing）；total_api_duration_ms 保留 0 並註明 transcript 未記錄。Diff 內部一致：HistoryEntry::Assistant 新增 usage 欄位後，所有 pattern match 與測試建構皆同步更新；default.rs print_prompt_text 拆分與 baseline 268→258 在同一 commit；無與任務無關改動、無備份／暫存檔、無憑證，亦未碰 scripts／.github／AGENTS.md（baseline 下修除外）。cargo check/test 與 module_lint 由 CI 及 merge-guard 腳本另判，不在此判定內。另觀察：usage.rs 搬移定價邏輯後尚有未使用匯入（DATA_RESIDENCY_FACTOR 等），僅為警告層級，建議順帶清理。
