**Task ID:** PR-623-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-100 的 PR #623（swe 分支 `SA-100-swe-20262231`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5fda4b40697690dd984666c01451e9ca75fe425d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-623/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-100 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-623/PR.diff | 615／446 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-623/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-623/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5fda4b40697690dd984666c01451e9ca75fe425d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-623-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5fda4b40697690dd984666c01451e9ca75fe425d
**Review：** PASS

審查方式：讀完整份 diff、REQ-081、backlog SA-100／D-124 兩列，以及 worktree 內的 interactive.rs、bar_input.rs、auto_recap.rs、usage.rs、remote_control.rs。只做靜態審查，沒有執行測試；測試與驗收腳本結果引自 PR 說明。

符合 PM 的 Redo 範圍：互動 `/usage`、`/cost`、`/stats` 與 `ommd usage` 共用 `report()`，含方案用量、last-known、錯誤訊息與 breakdown；d／w／r 在逐行輸出與固定底部區都有接上，並有 pty 測試；固定印 $0.0000 的 `handle_usage` 與 agent crate 的複本已刪除。

AC-081-01 的 `/clear` 歸零未做，不列為本 PR 缺陷：backlog SA-100 列的 PM 裁決指定由 D-124 完成，合入後重驗。驗收腳本 #1、1i 目前仍 FAIL，SA-100 在重驗通過前不可視為全部驗收通過。

驗收腳本的兩處修改合理：歸零判斷改為比對「Session 區塊：資料不足」是變嚴；5i 只濾掉指令回顯列。

不擋合併的注意事項：
（1）`SlashCommandHandler::handle_command` 不再處理 `/usage`、`/cost`、`/stats`、`/usage-credits`，remote control 走此路徑會得到 `Unknown command`。但 remote_control.rs:200 原本就不把斜線指令的結果送回 client，所以目前沒有可見的行為差異；日後修正該處時需一併接上用量指令。
（2）用量指令讀 `handler.session_id()`，D-124 合入時 `/clear` 換新會話必須同步更新這個值，否則 `/usage` 仍顯示舊會話用量。
（3）D-113（#644）的 endpoint 信任豁免需補上 `/stats` 與帶 d／w 參數的寫法，由後合入者處理（PR 說明已列）。
