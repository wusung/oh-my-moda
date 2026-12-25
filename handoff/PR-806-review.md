**Task ID:** PR-806-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 REGRESS-37f7cf48f 的 PR #806（swe 分支 `REGRESS-37f7cf48f-rel-swe-20262407`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0d17a7af12e7e73d4b7ef2e0b5650818eff8d5ed
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-806/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| REGRESS-37f7cf48f-rel-swe-20262407 | /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-806/PR.diff | 128／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-806/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-806/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0d17a7af12e7e73d4b7ef2e0b5650818eff8d5ed`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-806-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0d17a7af12e7e73d4b7ef2e0b5650818eff8d5ed
**Review：** FAIL

- REGRESS-37f7cf48f-rel-swe-20262407｜實作缺陷｜`auto` 互動模式下，有變更的 `remove` 不帶 `discard_changes` 時，使用者同意後仍不移除（REQ-189 FR-189-13 表 7f `auto` 欄「詢問本機使用者」、AC-189-33）。重現：本會話建立的 worktree 有 1 個未追蹤檔案，模型呼叫 `{"action":"remove"}`，使用者看到「Removing it will discard this work permanently」後按同意；結果回「Confirm with the user, then call ExitWorktreeTool again with discard_changes: true」，檔案與 worktree 都還在，模型重呼叫後使用者再被問一次。原因：`auto_ask` 走 `pending_removal`（oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs:301-302）而詢問；傳給執行端的 `approved` 仍取自 `loss`→`discarded`，此時為 `None`（同檔 215-217、296-298；loop_/pre_tool_hook.rs:121、loop_/tool_call.rs:46、89）；`Current::remove` 在 `!discard` 時直接 bail（exit_worktree_tool.rs:91-96），使用者的核准沒有作用。修正方向：`AutoAsk` 經核准後，把核准的 `Loss` 傳到執行端並允許移除，同時保留「核准後內容有變就拒絕」的重驗；`-p` 維持拒絕。

其餘部分：`AutoAsk` 在 deny 規則與 hook 詢問之後判定、不送分類器；`d249_exit_modes` 的期望值改動與 FR-189-13 現行條文一致。本次為靜態審查，未執行程式或測試。

**備註：**
- AC-189-33 的互動 PTY 情境缺端到端測試：不帶 `discard_changes` 的 `remove` 同意後的結果、以 `path` 進入庫外 worktree（7e）的詢問、分類器請求次數為 0。修正時一併補上。
- `d249_exit_approval.rs:57` 的說明仍寫「`auto` 模式沒有審查結果時」先詢問，現行行為是 `auto` 一律詢問。
