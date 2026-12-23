**Task ID:** PR-730-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-177 的 PR #730（swe 分支 `D-177-swe-20262342`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3c007d2f0b0d3bf0f5dd1edba932f6eb903d581f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-730/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-177 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-177-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-730/PR.diff | 745／163 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-730/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-730/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3c007d2f0b0d3bf0f5dd1edba932f6eb903d581f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-730-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3c007d2f0b0d3bf0f5dd1edba932f6eb903d581f
**Review：** FAIL

- D-177｜需求待釐清｜`disableAllHooks` 不是布林時，實作與 REQ-167 FR-167-08、AC-167-14（06b5e2ca5，PM 已採用，晚於本 PR head）有三處不一致，rc.1 又以 AC-167-01～14 驗收：(1) managed 的 `disableAllHooks` 非布林，條文要求啟動失敗；`hook_policy.rs` 的 `take_invalid_managed` 只警告並忽略該鍵，managed hooks 照常執行，測試 `invalid_disable_all_hooks`、`invalid_managed_disable_all_is_ignored_alone` 與 `docs/usage.md` 也固定為此行為。(2) 非 managed 檔有 PreToolUse、但沒有 `permissions`（或為空）時，條文要求 fail-closed、不得放行；`hook_on_failure.rs` 的 `drop_invalid` 只在同檔有 `permissions` 內容時才 fail-closed，此情況把關 hook 被移除、工具照常執行，只有警告。(3) 同檔有 PreToolUse 與 `permissions` 時，條文寫 `permissions` 照常採用、只擋該事件；實作移除同檔 `permissions`，並使需要權限的呼叫一律拒絕。PM 裁決同時寫「比照 `onFailure` 不合法」，而該既有做法（FR-145-07）正是 (2)(3) 的現況，與 AC-167-14 互相矛盾；(1) 未列在 swe 提請確認的五項差異中。請 PM／sa 逐項裁定以條文或實作為準：以條文為準則 swe 改程式、測試與 usage.md；以實作為準則 sa 修訂 FR-167-08、AC-167-14。

審查範圍：PR.diff 全部讀完，並對照該 worktree 的 `settings.rs`、`layer_merge.rs`、`hook_on_failure.rs`、`hook_command.rs`。只讀審查，沒有執行測試。

其餘未發現問題：各層 hooks 合併、managed `disableAllHooks` → `allowManagedHooksOnly` → 其他層 `disableAllHooks` 的順序、專案層 `false` 視為未設定、`allowManagedHooksOnly` 非布林時啟動失敗、`/goal` 使用同一份結果、停用的 hook 不警告，都符合 REQ-167 對應條文；去重比對 `HookCommand` 全部欄位，符合 FR-004-16。沒有無關改動、憑證或備份檔；`crates/` 外的三個檔都是本任務文件。
