**Task ID:** PR-682-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-183 的 PR #682（swe 分支 `D-183-swe-20262291`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1b0bbfac0e9b2dbec4a4b493d54b17b662a9d055
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-682/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-183 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-183-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-682/PR.diff | 582／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-682/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-682/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1b0bbfac0e9b2dbec4a4b493d54b17b662a9d055`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-682-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1b0bbfac0e9b2dbec4a4b493d54b17b662a9d055
**Review：** PASS

依 backlog D-183 列與派工單逐條核對（以讀程式與測試碼為準，review 沒有執行測試；CI 由腳本判定）。

送出端：PreToolUse hook 與核准工具共用 `to_claude_input()`，Read、Write、Edit 加上絕對路徑的 `file_path`，`path` 保留。正規化函式與 `FileTarget::resolve()` 開檔所用的相同；模型自帶的 `file_path` 會被 `path` 算出的值覆寫。其他工具與模型 schema 不變。

回傳端：`from_claude_input()` 在只改一欄時以該欄為準，兩欄改成不同檔案時拒絕，都沒改時沿用原 `path`。改寫後的參數經 `check_before_run()` 重驗 deny 規則、worktree 隔離與 PreToolUse hook，執行時再過工作目錄圍欄。

驗收要求的情境都有對應測試。crates/ 外只改 docs/usage.md 與任務筆記，皆屬任務範圍；沒有發現無關改動、暫存檔或憑證。

不擋合併的觀察：改寫後的路徑只重驗 deny，不會重新詢問 ask 規則或受保護路徑，核准工具的 allow 即視為同意。這是 main 既有流程，swe 已在派工單 Reply 說明。
