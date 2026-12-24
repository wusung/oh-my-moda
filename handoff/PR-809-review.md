**Task ID:** PR-809-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-105 的 PR #809（swe 分支 `D-105-swe-20262415`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 48b72ba8ca7071c9cd7d0b1002a080dbfc69454c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-809/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-105 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-105-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-809/PR.diff | 43／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-809/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-809/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `48b72ba8ca7071c9cd7d0b1002a080dbfc69454c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-809-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 48b72ba8ca7071c9cd7d0b1002a080dbfc69454c
**Review：** PASS

### 審查摘要

- 驗收對應：AC-180-20（主對話請求有 `thinking`）。`thinking::attach` 改為回送非空白 thinking（含無簽章），續回合 assistant 以 thinking 開頭，`tool_turn_lacks_thinking` 不再停用 thinking。空白 block 仍不回送；分類器請求 `without_thinking` 未改，符合 AC-180-20 的分類器側條件。
- 持久化不變：`live_turn.rs` 仍以 `is_replayable()` 過濾，無簽章 thinking 不寫入 session 歷史（與 D-089 一致）。
- 測試：新增 `unsigned_thinking_is_replayed_so_tool_continuation_keeps_thinking` 與 `non_blank_thinking_and_redacted_blocks_are_replayed`，覆蓋 attach → translate_prompt → apply_budget 路徑；空白 block 不回送有斷言。未執行 cargo（本審查唯讀），測試結果以 PR 紀錄為準。
- 範圍：diff 僅 thinking.rs、其 tests.rs、docs/notes/swe/D-105.md；未觸及 scripts／hooks／策略面／憑證；自動檢查無異常。
- 風險（非阻擋）：真實 Anthropic 端點若在續回合收到無簽章 thinking，回送會被 400 拒絕。PR 依據為「真實端點不回傳無簽章 thinking」，此前提未在本 PR 內驗證，已於 PR 說明列為 qa 於 rc 實測項目；合入後應以該實測結果確認。
- `is_replayable()` 仍有呼叫者（live_turn.rs），無遺留無用程式碼。
