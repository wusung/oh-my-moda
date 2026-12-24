**Task ID:** PR-719-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-351 的 PR #719（swe 分支 `SA-351-swe-20262331`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8d00ea2adca56b381cdc9983c379fa98c37572e3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-719/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-351 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-351-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-719/PR.diff | 700／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-719/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-719/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8d00ea2adca56b381cdc9983c379fa98c37572e3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-719-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8d00ea2adca56b381cdc9983c379fa98c37572e3
**Review：** PASS

摘要：已讀完整 diff、REQ-314、派工單與相關原始碼（catalog、agent、terminal_text、prompt_text）。以下為靜態讀碼結論，未自行執行測試。

FR-314-01～05 均已實作：依伺服器名稱排序，沒有說明時整段省略；上限預設 4,096 字元，截斷不切斷 UTF-8 或跳脫後的標記；先移除控制字元再跳脫 `<` 與行首的 `#`、`##`，伺服器名稱同樣處理；未連線、未核准、被排除的伺服器與 `--bare` 不送；內容在會話開始時固定，`refresh()` 不會更動。`--bare` 於連線 MCP 前已設定，判斷順序正確。AC-314-01～05 各有檢查 stub 模型實際請求的測試；工具全部被 deny 時仍送出，符合 OQ-1 裁決。

未發現使用者輸入造成的 panic、錯誤被吞掉、刪除既有行為、無關改動、scripts／hooks 改動、暫存檔或憑證。crates/ 外的兩個檔案是派工單要求的文件。

不影響判定的事項：派工單 L3 的「HTTP 伺服器送出說明」未驗證，原因是 ommd 尚不支援 HTTP MCP 傳輸，swe 已在 PR 說明與 Reply 揭露；REQ-314 的共同驗收條件只要求 stdio。HTTP 傳輸完成時需補此案例。
