**Task ID:** PR-598-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-210 的 PR #598（swe 分支 `SA-210-swe-20262200`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 11cddfc64b4dee7f9023b2cc5f138821651dd393
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-210 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-02.diff | 2314／160 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `11cddfc64b4dee7f9023b2cc5f138821651dd393`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-598-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 11cddfc64b4dee7f9023b2cc5f138821651dd393
**Review：** FAIL

- SA-210｜實作缺陷｜使用固定底部區時，啟動前預先輸入的多行不再逐行提交，與 main 既有行為（`ac154_multi_line_pretype_in_order`、REQ-154 FR-154-04「同序、同內容」）不符，PR「行為變更」也未列出。路徑：`interactive.rs` 的 `read_stdin_units` 呼叫 `bar_input::read` 時沒有傳入 `stdin_pre_typed`；`read_burst()` 把 stdin 現有的位元組一次讀完，`Waiter::feed(&bytes, true)` 看到第一行之後還有換行，就整批以一個 `Read::Raw` 回傳，再由 `process_stdin_line` 當成一次貼上。結果：(1) 預打 `a\nb\n` 變成一次提交，main 是兩次；(2) 預打 `2+3=?\n2+3=?\n/exit\n`（即該測試的輸入）會先被 `collapse_echo_duplicate` 刪掉一行，只送出一次提問。逐行路徑以 `may_drain_stdin(is_interactive, stdin_pre_typed)` 避開此問題，底部區路徑沒有對應處理。現有測試的 pty 沒有設定視窗大小（0x0），走的是逐行路徑，所以照樣通過。修正方向：把 `stdin_pre_typed` 傳進 `bar_input::read`，預先輸入時以 `burst=false` 處理（其餘行留在 pending 逐行提交）；補一個有視窗大小的預打多行測試（含兩行相同的情況）。同一輪請一併處理一個發生機率低的競態：`turn_interrupt.rs` 的 `run` 在區塊結束時先 `join` Esc 監看執行緒，之後才呼叫 `cancel_prompts()`；若監看執行緒在檢查 `prompt_waiting()` 之後、`read_cycle` 取得 stdin 鎖之前（中間多了 `bottom_bar::tick()`）遇到提示開始，它會卡在提示持有的 stdin 鎖，此時按 Ctrl+C 會停在 `join`，直到使用者按 Enter。請在 `join` 之前先通知提示取消。

審查摘要：以上由讀程式碼推得，本輪為只讀審查，未實際執行。上一輪退回的兩項（權限提示中斷後底部區停止更新、turn 中縮小後 ECHO 維持關閉）已修正主要路徑，且各有 tmux 畫面測試；第一項只剩上述競態。固定六列、縮放重繪、多行往上長高、預設狀態列與 FR-207-14 相符，工作中可輸入與 FR-207-11 相符。範圍檢查：未發現憑證、備份檔、巢狀重複目錄或無關改動；`scripts/module-baseline.json` 只把 `interactive_loop` 的行數上限由 230 降為 225，屬合理收緊；`d018_input_echo.rs` 與 `sa210_pty.py` 的修正在 PR 說明中有交代。
