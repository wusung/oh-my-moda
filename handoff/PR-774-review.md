**Task ID:** PR-774-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-268 的 PR #774（swe 分支 `D-268-swe-20262384`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ea40efb0da2bf0d5e255a4776ee7f9230db94814
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-774/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-268 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-268-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-774/PR.diff | 725／44 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-774/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-774/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ea40efb0da2bf0d5e255a4776ee7f9230db94814`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-774-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ea40efb0da2bf0d5e255a4776ee7f9230db94814
**Review：** PASS

摘要：以讀碼審查，沒有執行測試。範圍 1～4 都有對應的實作與測試，沒有發現需要退回的缺陷。

路徑處理：`launch_paths::apply` 在讀取設定、proxy_check、信任判定與建立 worktree 之前執行，先檢查再以啟動目錄轉為絕對路徑。worker 與 `respawn` 以紀錄的 `original_dir` 解析；沒有 worktree 時仍以會話目錄解析。`respawn` 在終止舊行程之前檢查檔案。內容損壞的設定檔仍由載入端 fail-closed。

行內 JSON：檔案以排他方式建立，權限 600，目錄權限 700，並以 flock 區分使用中與遺留的檔案。背景 worker 以原參數另存自己的一份，前景結束時移除的是前景那一份。沙箱把新目錄列為唯讀，寫入失敗時結束碼為 1。語法錯誤的訊息只有行號與欄位。

不擋合併的觀察（一）：互動提示列第 3 次以上的 Ctrl+C 走 `_exit(0)`，不會執行 `atexit`，行內設定檔會留到下次以行內 JSON 啟動時才清掉。檔案權限為 600，與 usage.md 對強制結束的說明一致。

不擋合併的觀察（二）：`respawn` 的 `trust::print_ignored` 仍以會話目錄解析紀錄中的相對 `--settings`。只影響「忽略的 allow 規則」提示，不影響實際載入的設定。

不擋合併的觀察（三）：swe 提出的 `OMMD_MANAGED_SETTINGS_FILE` 相對路徑問題不在 D-268 範圍，由 lead 決定是否另開。swe 沒有執行完整的 workspace 測試，以 CI 結果為準。
