**Task ID:** PR-759-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-194-main 的 PR #759（swe 分支 `D-194-main-swe-20262332`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3713babd0ebfb960a322f73706f66574d5da5422
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-194-main | /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-main-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-01.diff | 1986／172 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3713babd0ebfb960a322f73706f66574d5da5422`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-759-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3713babd0ebfb960a322f73706f66574d5da5422
**Review：** PASS

摘要：讀完兩份 diff、REQ-289 f-3／AC-289-09，並對照 worktree 原始碼。只讀碼，沒有執行測試；測試數字來自 swe 的 Reply，仍以 CI 為準。本單表列的 `D-194-main-merge-platform.md` 不存在，實際讀的是 `handoff/D-194-merge-platform.md`（Head 與 PR 編號相符）。

前一輪缺陷已修正：`inline.rs` 的 `Script::expand` 先從共用的 `Budget` 扣除腳本、引數與環境變數的長度，`vars/replace.rs` 在每次複製前再扣除，不夠就停止。超過上限時走 `unread`，同時看腳本與引數是否含刪除命令，看不出來就視為關鍵路徑。每執行一個腳本至少扣 100，因此多種讀法逐層相乘的次數也有上限。大括號、`$(pwd)` 代入、相接的 `xargs`／`find -exec` 各有上限與固定測試。

符合需求：f-3 與 AC-289-09 的 `-c` 案例（含不應誤擋的案例）、HOME／PWD 可能重設、帶重新導向的設定都有對應的實作與測試。`Parsed.rest` 取代 `leading` 模式的 `operands`，兩個呼叫端（`wrapper.rs`、`inline.rs`）都已同步。絕對路徑改為只判定一次，`check.rs` 對沒有目錄的絕對路徑以 `/` 為基準，結果不變。沒有與任務無關的改動、暫存檔或憑證；`crates/` 外只有 usage.md 與工作筆記。

以下是讀碼推得、不擋合併的邊界情況，建議另案處理。

一、漏判：`sh -c "bash -c $X\$'rm -rf ~'"`，`$X` 是空的時會執行刪除。`bash_only.rs` 的 `decoded` 以順序對應看不出內容的字元與 `token.expansions`，但外層帶入的代號不在 `expansions` 內，卻會先用掉一段，後面的 `$'…'` 因此沒有解開。性質與已列為已知未處理的 `sh $X -c '…'` 相近。

二、偏嚴：最外層命令含 `$'…\'…'` 時，以 dash 讀法可能解析失敗，只要文字中有 `rm` 就視為關鍵路徑，例如 `echo $'it\'s'; rm -rf sub`。方向是從嚴，`sh` 為 dash 時這個命令本來就有語法錯誤。

三、遞迴深度：腳本 40 層、每層相接的指令 40 層、每層群組 40 層是分開計算的，現有測試沒有三者同時接近上限的案例。正式執行時判定在主執行緒，堆疊通常是 8 MB；沒有證據顯示會溢位，建議補一個組合測試確認。

四、`within_a_second` 量的是實際時間，CI 負載高時可能誤報；失敗時先看 CPU 時間，不要直接放寬上限。
