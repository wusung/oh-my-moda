**Task ID:** PR-598-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-210 的 PR #598（swe 分支 `SA-210-swe-20262200`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cf99b04e6152797e7a5e15f72f498b1c319d1498
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-210 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-01.diff | 2161／158 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cf99b04e6152797e7a5e15f72f498b1c319d1498`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-598-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cf99b04e6152797e7a5e15f72f498b1c319d1498
**Review：** FAIL

- SA-210｜實作缺陷｜在 y/n 權限提示按 Ctrl+C（或被 `ommd stop`、逾時中斷）後，底部區在後續 turn 停止更新，違反 FR-207-11／FR-207-14。路徑：`agent/src/loop_/prompt_answer.rs:139` 與 `classifier.rs:456` 以 `spawn_blocking` 讀答案；中斷只丟棄 turn future，讀取執行緒仍持有 `PromptGuard`。`Turn::drop` 先把 `BUSY` 設為 false，沒有清 `Bar.paused`；之後讀取執行緒讀完一行，`on_prompt(false)` 因 `!BUSY` 提早返回，`paused` 一直是 true，收起的 `draft` 也沒放回。`begin_turn` 同樣不重設 `paused`，所以下一個 turn 的 `tick()` 每次都提早返回：進度列不出現、不處理縮放，且 ECHO 已關閉，鍵入的字看不到；`set_status()` 也不重繪。要等到下一次 turn 內的提示正常結束才恢復。修正方向：`Turn::drop`（或 `begin_turn`）重設 `paused` 並放回 `draft`，`on_prompt(false)` 不可只依 `BUSY` 決定是否還原；補 tmux 測試：權限提示中按 Ctrl+C，再送下一則訊息，確認工作中進度列與鍵入文字可見。
- SA-210｜實作缺陷｜turn 期間終端縮到放不下底部區（小於 20x10）時，該 turn 剩餘時間 ECHO 維持關閉。`tick()`→`paint()` 把 `ACTIVE` 設為 false，但 `begin_turn` 關閉的 ECHO 要到 `Turn::drop` 才恢復，鍵入的字看不到。此時若出現 y/n 提示，`on_prompt(true)` 因 `!active()` 提早返回，不開 ECHO、也不收起打到一半的字；`stdin_echo_suspended()` 又因 hook 已登記而固定回傳 false，結果答案不顯示，且先前打的字會併入答案。修正方向：退回逐行輸出時立即恢復 ECHO，提示端的草稿收起與 ECHO 處理不可依賴 `active()`；補 turn 中縮小的測試（現有 `tiny_terminal_falls_back` 只測閒置）。

摘要：以上由原始碼追出，未實際執行（本角色只讀）。其餘部分符合派工單：六列順序、DECSTBM 固定、閒置與工作中縮放、多行往上長高、預設狀態列、正常離開／SIGTERM／Ctrl+Z 還原，均有對應實作與 tmux 測試。`scripts/module-baseline.json` 只下修 230→225；`d018_input_echo.rs` 與 `sa210_pty.py` 的修正與驗證本任務有關，可接受。

既有問題（不列入本次退回理由）：權限提示被中斷後，殘留的讀取執行緒會吃掉使用者輸入的下一行，main 原本就如此；本 PR 的閒置輸入改為關閉 ECHO，這一行現在連顯示都沒有，修第一項時建議一併處理。

部署前注意：swe 在派工單 Reply 指出 `scripts/lib-roles.sh:103` 的閒置偵測比對不到新的最後一列（模式列），需另案處理；本次未核對該腳本。
