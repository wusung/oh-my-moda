**Task ID:** PR-731-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-217 的 PR #731（swe 分支 `D-217-swe-20262335`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 23dccd96b3174c5536f978865ad19f8e93642863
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `23dccd96b3174c5536f978865ad19f8e93642863`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-731-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 23dccd96b3174c5536f978865ad19f8e93642863
**Review：** PASS

審查方式：讀完兩份 diff，並對照分支 worktree 的 `loop_.rs`、`prompt.rs`、`stdin_gate.rs`、`turn_interrupt.rs`、`esc_watch.rs`、`history_injection.rs` 與 REQ-316 A 階段條文。只讀程式碼，未執行測試；測試結果以 CI 為準。

D-217：進行中的狀態放在 `HistoryRecorder`（各複本共用），所有中斷來源都在丟棄 future 之後、`Interrupt` hook 之前由 `finish_interrupted()` 收尾一次。缺少的結果接在已有結果之後，再補已收到的文字與一則說明；沒有簽章或沒收完的 thinking、收到一半的工具呼叫都不寫入。模型呼叫失敗時清掉已收到的文字，符合 D-109。歷史緩衝只增不減，以回合起點筆數切分正確；多則使用者訊息（D-198）只補尚未寫入的部分。舊會話只在記憶體補結果，不改寫檔案。

D-218：只在回合監看 Esc 時設定 `VEOL`，以 RAII 還原；ESC 序列沿用 30 ms 判斷與 `split_esc`。按 Esc 後，權限詢問與工具內的詢問都等到回合被丟棄才放行，不會跳出下一個詢問或送出請求。`-p` 與回合以外的詢問不受影響。

改動範圍：`docs/notes/swe/D-217.md`、`docs/usage.md` 與任務相關；`d198_queue.rs` 的期待值只多了中斷說明，與新行為一致。沒有改 scripts／hooks，沒有備份檔或憑證。

已知限制（不影響判定）：詢問中按 Ctrl+Z 再恢復後，該次詢問的 Esc 不會立即生效，已寫入 usage；工具剛完成但結果尚未寫入時中斷，會標為「執行中被中斷」；真實端點是否拒絕缺少結果的請求未驗證。PR 說明的「#715 尚未合入、順序未測」已過期，`d217_queued_messages.rs` 已涵蓋。
