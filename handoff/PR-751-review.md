**Task ID:** PR-751-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-236 的 PR #751（swe 分支 `D-236-swe-20262360`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 75d31791dbdc27246c2d7c4d80b2e48623602b02
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-751/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-236 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-236-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-751/PR.diff | 556／72 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-751/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-751/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `75d31791dbdc27246c2d7c4d80b2e48623602b02`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-751-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 75d31791dbdc27246c2d7c4d80b2e48623602b02
**Review：** PASS

已讀完整 diff，並對照 REQ-315 FR-315-07「位置」、AC-315-17（含 PM 2026-12-24 核准的縮窄例外）與 worktree 的 `bottom_bar.rs`、`live.rs`、`layout.rs`、`live_reply.rs`、`term.rs`。本次只讀碼，沒有執行測試；測試結果以 CI 為準。

位置與間距：暫時區從對話區游標處以相對移動繪製，先讓出「列數」個位置再上移，下方固定留一個空白列，與確定後的內容同一起點，符合需求。上限 `preview_rows` 在最小終端（10 列）仍放得下。

狀態轉換：詢問開始、回合結束、縮放、Ctrl+Z 恢復、退回逐行模式時，`shown` 都會清除或隨清屏歸零；游標停在輸入列時不會有暫時區，不會誤清輸入列。`print_above` 以有上限的 `try_lock` 等待，沒有死鎖；未登記 printer 時（例如 `-p`）直接輸出，行為不變。

測試改動：`d214_live_reply` 只對「沒有換行而且曾縮窄」放寬重複，仍要求文字不遺失，符合 PM 例外的範圍。`d236_live_position` 改由實際畫面量出空間，位置斷言未放寬，剩餘空間改為恰為 3、2、1、0 列與已滿。`sa210_turn_status` 不屬於本任務，但只是把固定等待改成條件等待，斷言保留，可接受。

不擋合併的觀察：縮放後、下一次重繪前若剛好有其他執行緒印出，`print_above` 不會先清暫時區，該列可能短暫重疊並留下殘字，時間窗很短。其他直接 `eprintln!` 的警告由 D-247 處理。
