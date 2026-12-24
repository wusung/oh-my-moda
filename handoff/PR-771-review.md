**Task ID:** PR-771-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-248 的 PR #771（swe 分支 `D-248-swe-20262372`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 06eff857bc4129a8aba59a70365cc04c32454484
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-771/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-248 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-248-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-771/PR.diff | 651／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-771/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-771/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `06eff857bc4129a8aba59a70365cc04c32454484`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-771-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 06eff857bc4129a8aba59a70365cc04c32454484
**Review：** PASS

審查方式為讀碼，沒有執行測試；測試數字以 swe 紀錄與 CI 為準。

符合範圍：worktree 只由前景建立，狀態存進背景工作階段紀錄。worker 與 `respawn` 須目前目錄等於紀錄的目錄才沿用，再以既有的 `state::verify` 核對庫與 `git worktree list`；使用者自行設定 `OMMD_BG_*` 而目錄不符時照常建立。識別碼沿用啟動時即移除的既有變數，沒有新增。`respawn` 在終止舊行程之前確認目錄、信任與 git 登記，失敗時舊行程不受影響。沿用的狀態含原目錄、`branch`、`base`，於第一次綁定會話時寫入狀態檔，符合 REQ-189 FR-189-17、18。L1～L6 都有對應測試；PR 沒有改動既有測試檔，L7 的結果依 swe 紀錄。

不影響判定的觀察：目錄路徑含非 UTF-8 字元時，紀錄的 `cwd` 是有損轉換，`own_record` 比對不會相符，worker 會再建立一次 worktree（讀碼推論，未實測，屬罕見情況）。`background/worktree.rs` 的 `own_record() ->Option` 少一個空格，只是格式問題。相對路徑的 `--add-dir` 與啟動後才失敗的 worker 前景不會得知，兩者已在 PR 說明列為已知限制，派工單也允許保留。
