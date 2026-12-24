**Task ID:** PR-760-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-252 的 PR #760（swe 分支 `D-252-swe-20262370`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 471e97869f76fa66f556065a1326517fe1ad2374
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-760/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-252 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-252-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-760/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-760/PR.part-01.diff | 1066／92 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-760/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-760/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `471e97869f76fa66f556065a1326517fe1ad2374`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-760-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 471e97869f76fa66f556065a1326517fe1ad2374
**Review：** PASS

摘要：兩份 diff 全部讀完，並對照 worktree 內的相關原始碼、派工單 L1～L6、backlog 的 D-252／D-211 列與 REQ-207 FR-207-14、REQ-315 AC-315-12。回合中、詢問中、回合剛結束、閒置中（含焦點監看、`/usage`、背景審查三個等待迴圈）都有恢復路徑，草稿與排隊訊息會交回，新測試涵蓋四個時段。沒有發現阻擋合併的缺陷，也沒有無關改動、scripts／hooks 改動、暫存檔或憑證。本審查只讀程式碼，沒有執行測試；測試次數與通過率引自 swe 的紀錄。

已核對的風險：新增的 SIGWINCH 處理函式會讓 `poll` 回傳 EINTR，src 內各個 `libc::poll` 等待點沒有把它誤判成 Ctrl+C 或 EOF。`底部區 → 佇列／即時回覆` 的取鎖順序一致，未見反向取鎖。底部區暫時收起時（`HIDDEN`），結束、Ctrl+Z 與訊號路徑仍會還原終端。

觀察一（不擋合併，讀碼推測、未實測）：`bottom_bar/resize.rs` 的 `resume_turn` 以草稿長度推算要往上清幾列，但逐行模式的等待動畫每 100 ms 以 `\r ESC[2K` 清掉游標所在列，且不計入 `terminal_output::count()`。回合中在過小的終端慢慢打出超過放大後一列寬的草稿，再放大時，可能多清掉上方的對話列。只影響畫面顯示，草稿不會遺失。

觀察二（不擋合併，讀碼推測、未實測）：`tool/sandbox/mount_check.rs` 的 `has_exited` 把 EINTR 當成「尚未結束」。沙箱命令收尾等待時若剛好縮放，佔位檔會留到下一個沙箱命令才清除，屬保守處理。

觀察三（版本文字）：`docs/usage.md` 寫 v0.11.0 起。發版計畫規定，切 v0.11.0 分支後才合入時 D-252＋D-211 改歸 v0.12.0；屆時 `docs/usage.md` 的版本須一併更正。
