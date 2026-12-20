**Task ID:** PR-480-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-118 的 PR #480（swe 分支 `SA-118-swe-20261938`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 26294546c7aa978011e1851627cdfaeb633bb382
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-480/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-118 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-118-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-480/PR.diff | 1223／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-480/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-480/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `26294546c7aa978011e1851627cdfaeb633bb382`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-480-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 26294546c7aa978011e1851627cdfaeb633bb382
**Review：** PASS

SA-118 Redo 補上了 PM 退回的缺口：`Hooks::run_interrupt` 現在有實際呼叫者 `turn_interrupt::run`，經 `run_agent_turn` 接上互動 turn（interactive.rs）、`/goal` 迴圈（goal_loop.rs）與 `-p`（default.rs）。對照 REQ-109 驗收條件：AC-01 由 Esc 監看（keyboard）與 SIGINT（signal）產生 person 來源；AC-02 由 `ommd stop <id>` 寫 `.stop` 要求檔產生 session 來源，`source_session` 取自 `OMMD_SESSION_ID`，取不到時用 unknown；AC-03 由 `OMMD_TURN_TIMEOUT_SECS`／SIGTERM 產生 system 來源（timeout／shutdown）；AC-04 中 `select!` 以 biased 讓 turn 完成優先，完成時不觸發 hook，登記檔由 RAII 移除；AC-05 先 drop turn future 再跑 hook，hook 結果忽略，黑箱測試驗證 marker 未出現；AC-06 由 `ommd hooks` 補 payload 範例與三種來源說明。單元測試 9 項、黑箱測試 5 項（實際二進位＋stub 端點）涵蓋上述路徑。`ommd stop` 對不存在的 id 仍回 not found，既有行為保留。SignalTrap 在 Drop 時還原原處置，提示列的 Ctrl+C 不受影響。y/n 提示一律改走 `stdin_gate::read_line`，與 Esc 監看器互斥，避免搶讀 stdin。沒有改到 scripts／hooks，沒有備份檔、巢狀目錄或憑證；`docs/notes/swe/SA-118.md` 是 swe 筆記，與任務相關。非阻擋觀察：一、turn 期間監看器關閉 ICANON，使用者在 turn 中預先輸入時，退格不會被終端處理，原始位元組會進入 pending；二、pending 內有多行、kernel 緩衝也有資料時，`drain_available_stdin` 可能讓行序交錯；三、被中斷的 turn 會設 `model_err`，貼上輸入在 quiet 模式下會略過下一次提示符。以上屬於 UX 邊角，留給 qa 實測時確認。
