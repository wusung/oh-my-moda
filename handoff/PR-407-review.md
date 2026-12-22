**Task ID:** PR-407-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-008 的 PR #407（swe 分支 `D-008-swe-20261862`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ab3fbb33a67df61d9590b5aae14fa3dced035544
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-407/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-008 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-008-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-407/PR.diff | 303／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-407/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-407/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ab3fbb33a67df61d9590b5aae14fa3dced035544`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-407-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ab3fbb33a67df61d9590b5aae14fa3dced035544
**Review：** PASS

判定摘要：D-008 單一任務，backlog 列為 Pending／Medium（backlog.md line 227），無 REQ 編號，故未另查 REQ 檔。實作採「session list 增列前台／非互動 session（含 id、起訖時間）」方案，符合合併單驗收條件：`--print` 建立的存檔 session 會在 `ommd session list` 的 `Stored sessions:` 區塊列出 id，`--resume <id>` 非互動會走 app.rs `load_existing` 並印 `Session: <id> (loaded)`。

逐項核對：所用 API 均存在且為公開（SessionStore::with_default_dir/list_sessions、SessionRecord 欄位、history::format_unix_utc、agent session::{BackgroundSession, SessionManager}）；`--session-id --print` 會建立記錄（load_or_create），`session list` 讀同一預設目錄（OMMD_SESSIONS_DIR 相容）；既存行為未刪除（worktree_path 原僅計算未輸出）。無 scripts／hooks／.claude／.github／AGENTS.md 改動，無備份暫存檔、巢狀目錄、憑證，無與任務無關改動。測試：list/tests.rs 三個純邏輯單元測試；tests/session.rs 新增自包含整合測試（隔離 HOME／SESSIONS_DIR／cwd、本機 mock 端點），涵蓋 list 可見 id 與 --resume 續接。模組化上限：list.rs 69 行、render_list 約 40 行，皆在 AGENTS.md 800／100 行限內；module_lint 僅掃 crates/*/src，tests/ 不在檢查範圍。

小觀察（不阻合，非實作缺陷）：整合測試中「resumed session must inject prior history」的斷言，與第 1 步的 --print 請求攜帶相同文字，無法單獨證實歷史注入；實際驗收仍以「session list 可見 id」＋「--resume 印 Session: {id} (loaded) 並正常結束」為準。
