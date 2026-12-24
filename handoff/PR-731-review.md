**Task ID:** PR-731-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-217 的 PR #731（swe 分支 `D-217-swe-20262335`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a283512a5092fdd0ed497ff44213ec22f87da32f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-731/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-217 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-217-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-731/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-731/PR.part-01.diff | 2099／49 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-731/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-731/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a283512a5092fdd0ed497ff44213ec22f87da32f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-731-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a283512a5092fdd0ed497ff44213ec22f87da32f
**Review：** PASS

摘要：已讀完兩份 diff，並對照 REQ-316 A 階段、D-217 交接單與 worktree 原始碼。本次為靜態審查，沒有執行測試。

D-217：進行中狀態放在 `HistoryRecorder`，由 `run_watched` 在丟棄回合 future 之後、`Interrupt` hook 之前收尾，所有中斷來源走同一路徑。補寫順序為使用者訊息、工具結果、已收到的回覆、技能內容、中斷說明；`turn.take()` 使重複收尾不會多寫。模型呼叫失敗會清掉已收到的文字，符合 D-109；未收完或沒有簽章的 thinking 不寫入，符合 D-089。舊會話只在記憶體補結果，不改寫檔案。`stream_status::generate` 改為一律呼叫 `generate_with_events`；Anthropic 的 `generate` 本來就轉呼叫它，其他模型用預設實作轉回 `generate`，行為等價。

D-218：詢問期間以 `VEOL` 接收 Esc，由 RAII 還原；沿用 `split_esc` 與 30 ms 等待分辨序列。`wait_if_escaped` 在回合被丟棄前不回傳答案，涵蓋權限詢問、分類器失敗後的詢問與工具自己的詢問。AC-316-01～08 都有對應的 PTY 測試。

先前暫緩合併的原因（`d217_queued_messages` 比對舊的排隊前綴）在此 head 已改為 `❯ queued`，與 `bottom_bar/queue.rs` 的現行畫面相符；交接單記載該檔 3 項測試通過。改動都與任務相關，沒有碰 scripts 或 hooks。

不影響判定的已知限制：工具剛完成、結果尚未寫入時中斷，會標示為執行中被中斷；詢問中按 Ctrl+Z 再恢復後，該次詢問的 Esc 不會立即生效（usage 已註明）；真實端點是否拒絕缺少結果的請求未驗證。
