**Task ID:** PR-635-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-094 的 PR #635（swe 分支 `D-094-swe-20262241`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 77757039279ad6b0f4d5ea4e68eb6486581486f4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-635/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-094 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-094-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-635/PR.diff | 538／167 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-635/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-635/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `77757039279ad6b0f4d5ea4e68eb6486581486f4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-635-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 77757039279ad6b0f4d5ea4e68eb6486581486f4
**Review：** PASS

摘要：已讀完整份 diff，並對照 REQ-115、退回檔 docs/acceptance/D-094.md 與分支原始碼。以下為讀碼結論，審查者沒有執行測試。

AC-115-06：`load()` 把各層設定檔的絕對路徑帶進錯誤訊息，陣列形狀錯誤的訊息也有路徑；列舉可用鍵的訊息都含 `serverName`、`serverUrl`、`serverCommand`。端對端測試涵蓋 managed、兩個使用者層檔案與專案層。

AC-115-07、AC-115-10：所有 `serverUrl` 規則改走同一套正規化與逐段比對。預設 port、結尾點、帳號密碼、沒有路徑、`..`、查詢字串、`#` 片段與 OQ-6 的處理都符合 FR-115-09、FR-115-10，單元測試涵蓋 AC-115-10 的規則類型。

AC-115-11：政策變數優先序為 managed `env`、啟動環境、`:-default`、使用者層 `env`，專案層不參與；端對端測試涵蓋全表 8 列，`serverCommand` 由單元測試涵蓋。`ommd -p` 的補測沒有自動測試，留給 QA 驗收。

後續事項（不影響本判定）：REQ-115 於 2026-12-23 依 REQ-299 修訂，未設變數改為保留原文、空字串算已設定，憑證類變數另有比對規則。本 PR 仍把未設變數換成空字串、空字串視同未設，這是既有行為；PR 依據的是修訂前的 REQ（4f9f8fcfc），新規則由 D-151（AC-299-15）負責。D-151 實作時須改 `denied_mcp/policy_env.rs` 的 `expand`、`process_env`、`expand_server`，以及 `policy_env/tests.rs` 中預期空字串的測試。

範圍：8 個檔案都與任務相關；移除的 `normalize_url` 在 crates 內已無其他引用；沒有改到 scripts／hooks，沒有備份檔或憑證。PR 說明揭露 `sa118_interrupt` 有一項測試在全套執行時失敗、單獨重跑通過；本 PR 沒有改到該程式，是否通過以 CI 為準。
