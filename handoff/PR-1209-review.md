**Task ID:** PR-1209-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-416 的 PR #1209（swe 分支 `SA-416-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f31305287506a9895468f002e68d1f17b85bfafc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-416 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-416-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/PR.diff | 872／38 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f31305287506a9895468f002e68d1f17b85bfafc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1209-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f31305287506a9895468f002e68d1f17b85bfafc
**Review：** PASS

**備註：**
- 決策流程已核對：標記工具歸為 `ToolClass::AlwaysAsk`；`protected::decision`（oh-my-moda/crates/oh-my-moda-config/src/permission/protected.rs:80-85）讓 DontAsk 拒絕、其餘模式詢問，allow 規則與 auto 分類器皆無法略過（tool_permission.rs:147-150 與 決策順序）；`-p` 無回答者與 `dontAsk` + PreToolUse `ask` 同樣拒絕。符合 REQ-402 FR-402-01～05 與 AC-402-01～05。
- `only_a_person_may_allow`（oh-my-moda/crates/oh-my-moda-agent/src/loop_/prompt_answer.rs:103-113）把 `--permission-prompt-tool` 的 `allow` 改為拒絕，訊息 `MCP tool requires user interaction; not supported via --permission-prompt-tool`，符合 FR-402-06；帶標記的 prompt tool 本身不被呼叫（sa416 `a_marked_prompt_tool_is_not_called`）。
- 子代理：`rules_for_subagents` 將父會話的 MCP 連線借給 `session_rules.approver`（approver.rs、session_rules.rs），子代理呼叫標記工具同樣拒絕，符合 FR-402-09（d440 與 sa416 測試皆有覆蓋）。
- HTTP session 換新後，傳輸層不自行重送 `tools/call`，改回 `SessionRenewed`，由 `McpSession::call` 重新列出工具並經 `refuse_unapproved` 再決定（client.rs `call_tool_checked`、http.rs `send_with_session`、mod.rs `call`），符合修正單與 sa416 `a_renewed_session_does_not_resend_a_marked_call`。
- CI：以 merge platform 註記為準，本地 `quick_test.py check` 與 GH Actions run 53160058062（13 項 sa416_）、run 53160468750（6 項 d440_）皆 QUICK PASS；不以測試為 FAIL 理由。
- 設計觀察（不列為 FAIL）：`call_tool_checked` 的重送迴圈在 `SessionRenewed` 後若新 session 仍被 404，會反覆 `list_tools`＋重送，沒有明確上限，終止於 list_tools 失敗或呼叫成功（client.rs:1208-1222），建議後續補上限；`McpSession::call` 每次呼叫都執行 `refresh()`（mod.rs:371），為批次中標記即時生效的設計取捨，非缺陷。
- 無動到 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無衝突標記、crates/ 外無 .rs；docs/usage.md:4881 的 "private-key" 僅為 mTLS 環境變數說明，非實際憑證。
