**Task ID:** PR-710-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-193 的 PR #710（swe 分支 `D-193-swe-20262322`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5f56fbf63d0a0ac90f38c6d4f7c84c7d752fb510
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-193 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-193-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/PR.diff | 427／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5f56fbf63d0a0ac90f38c6d4f7c84c7d752fb510`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-710-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5f56fbf63d0a0ac90f38c6d4f7c84c7d752fb510
**Review：** FAIL

- D-193｜實作缺陷｜大括號群組內「不一定執行」的設定被當成確定的固定文字，使原本的關鍵路徑變成可由 allow 規則放行（本 PR 造成的退步）。例：`a && { b; D=sub; }; rm -rf "$D"/*`。`bash_script.rs:270` 的 `finish()` 直接丟掉 `{`、`}`，不產生任何 Item；`b` 後面的 `;` 又把 `before` 設為 `Seq`，所以 `command.rs:178` 對 `D=sub` 算出 `certain = true`，`vars.rs:74-75` 記入 `known`，目標代入成 `sub/*`，結果是 `UnknownRemoval`。實際執行時若 `a` 失敗，`D` 未設定，命令等於 `rm -rf /*`。main 沒有 `known`，同一命令依 f-1 第一列判為關鍵路徑；現有測試 `a && D=sub; rm -rf $D/*` 也要求這種情況為關鍵路徑，只是沒測大括號。同一原因的寫法：`a || { b; D=sub; }; rm -rf "$D"/*`、`{ D=sub; } | cat; rm -rf "$D"/*`、`{ D=sub; } & rm -rf "$D"/*`（後兩者在子 shell 設定，外層的 `D` 仍是空的）。修正方向：大括號群組內的設定不記入 `known`，群組開始時的既有值也要能正確失效（例如 `D=sub; a && { b; D=; }; rm -rf "$D"/*` 須維持關鍵路徑），並把以上寫法加進 `variables_with_a_known_value` 的關鍵路徑清單。

其餘核對結果：f-2 全部例子、f-1 補充的五種變數寫法、`:?` 例外、只有反斜線的目標與 32 個候選目錄上限，讀碼判斷都符合 REQ-289 FR-289-05 與 AC-289-09。`tests/commands.rs` 有 4 個例子改為關鍵路徑，與 f-2 一致，沒有刪除例子。沒有無關改動、scripts／hooks 改動或備份檔；`docs/usage.md` 該節已標明 v0.11.0 起、尚未出版。以上依讀碼判定，審查端不能執行測試，缺陷例子未實際跑過。
