**Task ID:** PR-1147-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-387 的 PR #1147（swe 分支 `D-387-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c225cdbd8fb549c84fc36ac0308ef107b5d483cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-387 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-387-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/PR.diff | 308／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c225cdbd8fb549c84fc36ac0308ef107b5d483cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1147-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c225cdbd8fb549c84fc36ac0308ef107b5d483cf
**Review：** PASS

判定摘要：D-387（PR #1147，6 檔，+308／-3）實作「--permission-prompts auto 不得核准關鍵路徑的刪除」。唯一邏輯改動在 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs` `ask_user` 的 `NeedsPrompt` 分支：由原先僅 `loss.always_ask` 走使用者詢問，改為 `!hook_may_approve(call, approved)` 皆走 `answer_always_ask_with`；`hook_may_approve` 內部的 `may_approve` 已將 `ToolClass::Guarded { CriticalRemoval }`、`AlwaysAsk` 與 `loss.always_ask` 排除於 hook 核准之外，因此 auto 與 hook 共用同一界線，關鍵刪除（工作目錄本身、受保護路徑）一律由使用者或 `--permission-prompt-tool` 決定，auto 不再直接 `Allow(None)`。一般需提示呼叫在 auto 下仍自動核准，與 REQ-043 OQ-1 選 B（auto 維持現行自動核准、列為棄用別名）不衝突；本任務刻意收斂關鍵刪除。

新增測試 `d387_auto_prompts.rs`（172 行）已依驗收意圖覆蓋：auto 旗標／設定檔 `prompts=auto` 不刪工作目錄、刪子目錄對照通過；prompt-tool allow/deny 分別放行／拒絕；互動模式回答 n 回合中斷且不執行、y 執行；PreToolUse `ask` 在 auto 下不被核准；PreToolUse/PermissionRequest `updatedInput` 改寫後關鍵路徑不核准、子目錄仍核准。測試以 tempfile 目錄為根並斷言刪除目標與 HOME 在其內，僅於該範圍執行 rm -rf，符合自動檢查的安全預期。

`d183_approver.py` 僅增加 `APPROVER_BEHAVIOR` 環境變數（預設 allow），既有 D-183 行為不變。`main.rs` 僅註冊 `mod d387_auto_prompts` 與補上測試 ID 註解（// d387 等），無缺失模組。`docs/notes/swe/D-387.md` 與 `docs/usage.md` 已同步說明行為與未涵蓋項（UnknownRemoval 目標不列為關鍵刪除，auto 照舊核准）。自動檢查的其他項目（無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/AGENTS.md 變動、無資源類路徑）皆符合；usage.md:4845 的「私密鑰」旗為對 CLAUDE_CODE_CLIENT_KEY_PASSPHRASE 的環境變數說明，非真實憑證，且不在本 PR 改動行內。

PR 訊息與 Commit 未標 REQ 編號；已 grep 驗證最近的相關需求為 REQ-043（--permission-prompts）與 REQ-328（rm 執行攔截，另一個機制，不在此 PR 範圍），無缺失驗收條件。CI 方面：交接單註記的先前 CI FAIL（run 53028792672，active_registry 並行註冊／結束清理競爭）與 main 完全相同、與本任務無直接關聯；上一輪推送尚有 main 合併衝突，已列為重推教訓。本審查為唯讀代碼審查，未獨立執行此 head 的 CI，合併前請以 merge-guard 腳本的 build／test／lint 與 gh pr 可合併性為準。

**備註：**
- REQ-043 AC-043-08 將 `--permission-prompts auto` 描述為「維持現行自動核准」；D-387 讓 auto 對關鍵路徑刪除不再自動核准，屬刻意的行為收斂。如需嚴格對齊 REQ-043，建議由 SA/PM 釐清，此處不列為 FAIL。
- 此 head 的 CI 綠燈與 GitHub 可合併狀態未由本審查獨立驗證；合併門檻由 merge-guard 腳本另行判定。
- D-387 註記所列「UnknownRemoval（如 rm -rf "$DIR"）不算關鍵刪除，auto 照舊核准」為已知限制，非本 PR 缺陷。
