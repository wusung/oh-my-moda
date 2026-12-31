**Task ID:** PR-1008-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-202 的 PR #1008（swe 分支 `D-202-swe-20262658`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** aa29ccdd7949fdb0b078a56705cbe4d521df68c2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1008/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-202 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-202-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1008/PR.diff | 357／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1008/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1008/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `aa29ccdd7949fdb0b078a56705cbe4d521df68c2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1008-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** aa29ccdd7949fdb0b078a56705cbe4d521df68c2
**Review：** PASS

任務 D-202（PR #1008，head aa29ccdd7949fdb0b078a56705cbe4d521df68c2）：PreToolUse hook 的 `additionalContext` 送給模型。以 REQ-004 FR-004-13／14 與 AC-004-10／11（oh-my-moda/docs/requirements/sa/REQ-004-hooks.md）為判準，逐條核對：

- `hook/decision.rs`、`hook/stop.rs`：`additionalContext` 僅在 `hookSpecificOutput` 內且 `hookEventName` 與事件相同時採用；頂層、名稱缺失／錯誤、純文字輸出皆不送出；`deny` 的寬鬆解析不因 `additionalContext` 型別錯誤而變成放行（`hook_specific` 的 `Err` 分支）。
- `hook.rs`：`PreToolUseOutcome.contexts` 依設定順序收集全部 hook 內容，與決策分離，不影響 merge 判定。
- `pre_tool_hook.rs`：`hold_hook_contexts` 在每次工具呼叫前保留內容，不經權限判定與執行決策影響；`deny`、exit 2、規則拒絕、命令失敗均送達。
- `loop_.rs`／`streaming.rs`：整批工具結果全部加入後才 `flush_hook_contexts`；內容以 `HistoryEntry::Injected` 寫入訊息與會話紀錄，恢復會話時重放不重執行 hook；新回合 `discard_pending` 連同捨棄未送出內容；`shorten` 超過 10,000 字元時存檔並只送路徑與開頭 2,000 字元；`system_reminder::wrap` 轉義標記、移除控制字元，內容不會脫離標示範圍。
- `docs/usage.md`：補「PreToolUse hook 的 additionalContext」章節並改寫已知限制說明，與 v0.12.0 行為變更一致。
- `d202_pre_tool_context.rs`（新）：覆蓋各決策、失敗／拒絕、onFailure 仍擋、位置錯誤忽略、多 hook 順序、並行呼叫各自對應、超長與不安全內容、HTTP hook、resume 重放不重執、互動模式；`d196_*` 與 `main.rs` 做相關串接。

未發現可重現缺陷、未達成驗收條件、資安或資料遺失問題；未碰 scripts／hooks／.claude／.github／AGENTS.md，無備份暫存檔、巢狀重複目錄、衝突標記或憑證。CI 依合併單記載：hook、agent 單元測試與 d202_ 等 cli 整合測試於同一 head 均已通過。

**備註：**
- `output_limit::current()` 取不到會話目錄時（短暫性），`shorten` 會以「無法儲存完整內容」訊息取代預覽，送達本身不阻塞；屬設計兜底，非缺陷。
- `decides()` 將僅含 `additionalContext` 的輸出視為已判定，使「只輸出 additionalContext、結束碼非 0 或 2」的 hook 不顯示為失敗，符合 PR 摘要行為變更；此為設計取捨。
