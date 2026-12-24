**Task ID:** PR-782-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-047 的 PR #782（swe 分支 `SA-047-swe-20262388`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** da79fffa6532fa67ffb922c9441f8c7d0dc10861
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-782/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-047 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-047-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-782/PR.diff | 581／119 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-782/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-782/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `da79fffa6532fa67ffb922c9441f8c7d0dc10861`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-782-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** da79fffa6532fa67ffb922c9441f8c7d0dc10861
**Review：** PASS

審查方式：讀完整份 diff，並對照 worktree 的 `streaming.rs`、`tool_call.rs`、`slash_commands.rs`、`registry.rs` 與 REQ-047、REQ-208。只讀碼，未執行測試；測試結果以 CI 為準。

AC-047-03：退回檔列的兩個根因都已修正。`OK` 改在寫入端包進共用鎖之前送出，之後鎖只在寫入期間持有，串流 callback 不再死鎖；斜線指令與錯誤結果都會送回。每則回覆以結束標示收尾，內容行開頭的 `0x04` 會跳脫，用戶端讀到標示為止。新測試以真正的伺服器與用戶端對接，涵蓋多行回覆、連續輸入、模型錯誤與兩端斷線。

AC-047-05：工具表為空，模型仍要求 Bash 時會走到找不到工具的分支，不執行。斜線指令允許清單與實際分派使用相同的 `registry::find` 與空白切分，未發現可繞過的寫法；`/run`、`/skill`、`/config` 等已登錄但未放行的指令一律拒絕，新增指令預設拒絕。這項限制超出原退回原因，但修正回覆後若不加，遠端就能執行命令並看到輸出，屬必要改動。

其他檔案：`scripts/module-baseline.json` 只刪除已不需要的 `handle_connection` 例外，屬收緊；`docs/usage.md` 與筆記和本任務相關。未發現備份檔、憑證或無關改動。

不影響判定的觀察：
（1）`/help` 仍列出遠端會被拒絕的指令，使用者要送出後才知道不能用。
（2）遠端 `/context` 沒有會話紀錄可用，會改讀本機最近的歷史來計算用量，顯示的不是遠端會話的數字；這是既有邏輯，但本 PR 後遠端才看得到輸出，建議 PM 決定是否另立任務。
（3）不認得的斜線指令回覆 `Unknown command`，但視為成功，`-p` 結束碼為 0；這是原處理程式的既有行為。
