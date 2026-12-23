**Task ID:** PR-712-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-201 的 PR #712（swe 分支 `D-201-swe-20262323`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0f83602cc240089c2c7bc3896affa563b316b3e7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-712/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-712/PR.diff | 902／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-712/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-712/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0f83602cc240089c2c7bc3896affa563b316b3e7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-712-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0f83602cc240089c2c7bc3896affa563b316b3e7
**Review：** PASS

摘要：已讀完整份 diff，並對照派工單與 worktree 的 `layer_merge.rs`、`hook_on_failure.rs`、`hook_command.rs`、`plugin/loading.rs`、`plugin/layout.rs`。本審查只讀碼，沒有執行測試；測試結果以 CI 為準。

D-201：不支援或不明的事件在合併前逐檔警告，managed 與檔案層都有呼叫，safe-mode 先移除自訂項目再檢查。事件不支援時不重複警告類型，也不影響同檔的其他 hook 與 permissions。支援清單只剩 `hook_events.rs` 一份，共 3＋32＝35 個事件。外掛 hook 只計數並警告，不執行；讀取範圍限外掛目錄內的一般檔案。`args` 警告是 lead 追加項目，不顯示參數內容。

D-203：只在各檔案層合併前移除兩個白名單鍵的 `null`，`[]`、型別錯誤、managed 與 `deep_merge()` 的行為不變。測試涵蓋專案、local、`--settings` 三層與兩個鍵。

自動檢查列出的項目：`plugin/hooks/tests.rs` 是 crate 內的單元測試，不是流程 hook；`docs/` 三個檔都與任務相關。欄位錯誤與 `timeout` 警告改用安全的事件名稱，屬相關的小幅改動；改名後的失敗路徑指向陣列，`strip_failed()` 不會因此誤刪其他事件。

不影響判定的事項：swe 建議另開單處理「較低層白名單型別錯誤被較高層陣列取代」，本 PR 依派工單 B3 不改，請 lead 評估。
