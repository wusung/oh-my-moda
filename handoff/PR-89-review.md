**Task ID:** PR-89-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-206 的 PR #89（swe 分支 `SA-206-swe-1197`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 759d5de3c1e0f1bc529d137c6156b1a072e82c17
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-89/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-206 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-89/PR.diff | 8／72 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-89/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-89/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `759d5de3c1e0f1bc529d137c6156b1a072e82c17`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-89-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 759d5de3c1e0f1bc529d137c6156b1a072e82c17
**Review：** FAIL
- SA-206｜實作缺陷｜`run()` 迭代耗盡錯誤訊息以 `messages.len() - 1` 填寫「迄今工具呼叫數」，但 `messages` 可能預先包含系統提示詞、歷史紀錄與使用者提示詞等非工具呼叫訊息（原 code 用 `guard.progress.len()`），導致超限錯誤中的「Progress so far (N tool calls)」回報錯誤次數；應改用 `guard.progress.len()`。

其餘檢查項目無誤：僅 crates/oh-my-moda-agent/src/loop_.rs 一檔異動（+8/-72），未碰 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無憑證；commit 訊息含 SA-206；分支已合並 main 且無衝突。移除 FR-196-05 收斂提示注入、改為直接回傳 anyhow 錯誤，係本任務明示語義保留，與 REQ-196 FR-196-05 wrap-up 語義不符但以本單驗收條件為準，不列為缺陷。
