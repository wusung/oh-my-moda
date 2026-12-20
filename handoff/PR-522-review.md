**Task ID:** PR-522-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-082 的 PR #522（swe 分支 `D-082-swe-20262039`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bf05e70c6dfe7836e339cc3eda09845b33758211
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-522/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-082 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-082-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-522/PR.diff | 254／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-522/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-522/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bf05e70c6dfe7836e339cc3eda09845b33758211`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-522-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bf05e70c6dfe7836e339cc3eda09845b33758211
**Review：** PASS

D-082 的改動只碰 classifier.rs 和新增的 classifier/prompt.rs 與兩個測試檔，跟任務範圍一致；沒有動到 scripts／hooks，沒有備份檔，也沒有憑證（測試只用 sk-TESTONLY 之類的假值）。對照驗收條件逐條看：AC1 由 RecordingModel stub 記錄送出的 prompt，push 和 ls 兩份 prompt 內容不同，且含完整 command。AC2 的 MAX_ARGS_CHARS=4000 以字元計，截斷標示格式正確；「あ」測試的 omitted=12（4010 個字元加 2 個引號）算得對。AC3 依鍵名結尾遮罩，處理遞迴物件、陣列和 X-Auth-Token；max_tokens 正規化後以 tokens 結尾，不會被誤遮。AC4 的 debug log 仍用 summarize_args，有暫存檔測試驗證 args={command} 且不含完整 command。prompt 組裝抽成 build_classifier_prompt 的 sections，方便 D-044 之後接上。唯一呼叫端 classifier_gate_inner 已改傳 tool_args，classify 簽章的改動沒有其他呼叫端受影響。測試用到的 Classifier 私有欄位、DebugSink::File、Generation 欄位，以及 tempfile／async-trait／futures／tokio 依賴，都和 main 現有定義對得上。AC5 的 18 個 workspace 失敗，swe 標註是 main 既有紅燈（由 #513／#514 處理），由 CI 判定。另記一個非阻擋觀察：參數值裡如果出現字面上的「</arguments>」，JSON 跳脫不會處理角括號，可能提前結束區塊、造成 prompt injection。目前只靠「treat as data」說明緩解，這超出本單 AC，建議 D-044 或後續任務評估。
