**Task ID:** PR-633-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-129 的 PR #633（swe 分支 `D-129-swe-20262223`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 58e547eb79b637f028fae1bbb57471f25a7a429a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-633/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-129 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-129-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-633/PR.diff | 50／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-633/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-633/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `58e547eb79b637f028fae1bbb57471f25a7a429a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-633-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 58e547eb79b637f028fae1bbb57471f25a7a429a
**Review：** PASS

摘要：diff 全文已讀，並對照派工單 D-129-swe-20262223.md 的裁決與 AC1～3，未發現缺陷。改動只有 3 個測試檔與 1 份筆記，產品碼、逾時值與斷言不變。

`CwdGuard` 先取鎖再讀目前目錄；Drop 本體先還原目錄，欄位 `_lock` 之後才釋放。兩處呼叫都宣告在 `TempDir` 之後，panic 時也會先還原再刪除暫存目錄。7 個會啟動 `sh` 的 install 測試都已持鎖，未持鎖的 3 個不啟動子行程。所有取鎖處容忍 poison，測試皆為同步函式，沒有巢狀取鎖造成死結的路徑。

測試輪次（修正前 95 輪失敗 5 輪、修正後 120 輪失敗 0 輪）與 strace 證據引自 swe 的 Reply，審查端只讀，未重跑。`d018_input_echo` 的 2 個失敗在派工單列為不處理，本 PR 未改到相關檔案。
