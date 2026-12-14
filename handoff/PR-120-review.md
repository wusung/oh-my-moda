**Task ID:** PR-120-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-242 的 PR #120（swe 分支 `SA-242-swe-20261319`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 52052bae049c1e5edbe1a6b2aae39a9ff8f6b2d5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-120/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-242 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-242-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-120/PR.diff | 79／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-120/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-120/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `52052bae049c1e5edbe1a6b2aae39a9ff8f6b2d5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-120-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 52052bae049c1e5edbe1a6b2aae39a9ff8f6b2d5
**Review：** PASS

SA-242：PR #120 的 79 行新增全數落在 REQ-240 工具使用政策實作上（agent.rs、lib.rs 註冊並將政策文字推入系統提示詞；tool_usage_policy.rs 新增政策文字；tests.rs 對應單元測試；docs/notes/swe/SA-242.md 僅為 CI 失敗根因筆記）。政策文字涵蓋 FR-240-01 至 FR-240-07（Read/Grep/Glob/Edit/Write/WebFetch 優先於對應 bash 指令；build/test/git/package 允許 bash），以系統提示詞方式套用於所有互動與非互動（--print）模式，僅提供指引不攔截工具呼叫，符合 NFR-240-01/02/03 與 AC-240-01 至 AC-240-05 的可測試前提。測試已以 to_ascii_lowercase() 修正先前「Build」大小寫斷言導致的 cargo test panic；無刪除既有行為、無與任務無關的改動、無 scripts／hooks／備份暫存檔／巢狀重複目錄／crates/ 外的 .rs／憑證。建議 PASS，由 platform 以 merge commit 合併 main。
