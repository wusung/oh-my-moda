**Task ID:** PR-621-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-079 的 PR #621（swe 分支 `D-079-swe-20262228`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 62ab6f8e24e0c9f842f70379b15cd0955338f9b5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-079 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-079-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/PR.part-01.diff | 755／421 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `62ab6f8e24e0c9f842f70379b15cd0955338f9b5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-621-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 62ab6f8e24e0c9f842f70379b15cd0955338f9b5
**Review：** PASS

摘要：讀完兩段 diff，並對照 lead 裁決、驗收檔與 worktree 內的 `config.rs`、`local_store.rs`。本次為讀碼審查，未執行測試；測試結果以 PR 說明與 CI 為準。

驗收條件：新增與移除都在原始 JSON 上只動指定條目，三個設定檔與舊檔 `~/.claude/mcp.json` 共用 `entry_edit.rs`；整段覆寫的函式已移除，crates 內搜尋不到殘留呼叫。根節點、`mcpServers` 或中間層不是物件時，在寫檔前回錯誤。暫存檔加 rename、權限與 symlink 規則符合裁決 3。user、local 一律視為已核准，project 仍由設定層判定。舊檔來源標示以 `serde(skip)` 欄位實作，不會寫進設定檔。AC-1～AC-7 都有對應測試；AC-8 的 D-079.sh 結果由 swe 回報全部 PASS。

併入 main：D-137 的核准選擇改用 `edit_state_project` 寫入，判定與紀錄格式不變；差異只有 `~/.ommd.json` 為 symlink 時會保留 symlink，已有測試。

不影響判定：寫回後鍵的順序會依字母排序，屬裁決 8 明列的範圍外。`docs/notes/swe/D-079.md` 為交接單要求的筆記。未發現無關改動、scripts／hooks 改動或憑證。
