**Task ID:** PR-663-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-150 的 PR #663（swe 分支 `D-150-swe-20262275`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 656466b34988e559d9429532e9655dc2c94797d4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-150 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-150-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/PR.part-01.diff | 311／697 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `656466b34988e559d9429532e9655dc2c94797d4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-663-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 656466b34988e559d9429532e9655dc2c94797d4
**Review：** PASS

摘要：diff 全部讀完，並對照任務單、來源單與 worktree 原始碼。本次只讀，未執行測試；殘留與測試數據引自 swe 的 Reply。

AC 對應：AC1、AC2、AC5 依 swe 實測（修正後中斷與完整執行殘留皆 0；第 2 次 cargo test 為 2367 passed、0 failed；第 1 次有 `d053_mcp_scope` 一項失敗，該檔不在本 PR 改動內）。AC3 已用 Grep 核對：指定的 14 檔都引用 `common/pty.rs`，不再直接呼叫 `openpty`／`posix_openpt`。AC4 由 diff 核對：沒有刪除 `#[test]`，移除的 assert 都是開 PTY 與 fork 的檢查，沒有改到 `src/`。

正確性：兩端在開啟當下即帶 `O_CLOEXEC`，複製從端的 `try_clone` 也保留此旗標；`Drop` 只在子行程尚未回收時對其行程群組送 SIGKILL 並 `wait`。原本 fork＋execve 的檔案改用 `Command` 後，參數、環境變數、cwd 與結束碼轉換一致。`d018` 的 `finish` 改為借用，從端 fd 在後續 `tcgetattr` 時仍有效。

自動檢查項目：`docs/notes/swe/D-150.md` 是任務單要求的筆記；`sa064_login_cancel.rs:20` 是既有的測試假值，非憑證。大量刪除為重複程式碼搬移，PR 說明已註明理由。`d088` 現在多了控制終端，是收到掛斷通知的必要條件，swe 已揭露，不影響其斷言。
