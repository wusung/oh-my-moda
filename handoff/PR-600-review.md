**Task ID:** PR-600-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-106 的 PR #600（swe 分支 `D-106-swe-20262205`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a20f42a8264f5a648e79ab00eac85e514e0bc286
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-600/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-106 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-106-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-600/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-600/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-600/PR.part-02.diff | 2150／217 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-600/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-600/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a20f42a8264f5a648e79ab00eac85e514e0bc286`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-600-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a20f42a8264f5a648e79ab00eac85e514e0bc286
**Review：** PASS

摘要：讀完三份 diff，對照 REQ-168 B 節（FR-168-16～25、NFR-168-02／03）與 AC-168-01、18～31，未發現須退回的缺陷。本次只讀程式碼，未執行測試；測試數字為 swe 自報，build／test／lint 由 CI 判定。

核對結果：分類、額度、退避與重試迴圈集中在 `retry/`，anthropic 與 moda 共用。重試欄位在截斷摘要前由完整本文解析；thinking 與文字／tool_use 分開判斷；用盡後以 context 包裝，原錯誤型別仍可 downcast。429 與傳輸錯誤不觸發 fallback，5xx 有下一個可用模型時只重試 2 次。等待位於請求 future 內，中斷時一併丟棄；`/goal` 評估中斷後 goal 保留。C 節項目沒有夾帶。model crate 新增 `rand` 而改動清單沒有 Cargo.lock，屬正常：該檔被 `oh-my-moda/.gitignore` 排除。

非阻擋事項一：AC-168-22「工具不重複執行」與 AC-168-23「畫面無重複 thinking」只在 model 層驗證，沒有端對端測試（swe 已揭露），建議 qa 部署後補驗。

非阻擋事項二：fallback 鏈全部用盡時，錯誤沿用既有的 `all fallback models exhausted (...)` 摘要，只列各模型狀態碼，不含端點訊息與重試次數。FR-168-24 要求回報原錯誤與已重試次數，未說明鏈用盡時是否適用；此格式在本 PR 之前就存在。

非阻擋事項三：`GaveUp` 的顯示文字已含原錯誤，以 `{:#}` 印出錯誤鏈時（例：`loop_.rs` 的工具錯誤）原訊息會出現兩次，只影響顯示。

非阻擋事項四：moda 路徑新增 120 秒讀取逾時，非串流的長生成可能因此失敗。這是 AC-168-21／31 要求兩條路徑都處理 read timeout 的結果，文件已說明放寬方式；是否維持由 lead 裁決。
