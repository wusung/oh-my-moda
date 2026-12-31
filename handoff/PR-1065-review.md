**Task ID:** PR-1065-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-080 的 PR #1065（swe 分支 `D-080-swe-20262732`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 972658c911038be8a8de6c4069a10ba50177f008
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-080 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/PR.diff | 648／57 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1065/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `972658c911038be8a8de6c4069a10ba50177f008`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1065-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 972658c911038be8a8de6c4069a10ba50177f008
**Review：** PASS

D-080 / PR #1065（head 972658c91）審查摘要：依拒絕原因區分 MCP server tool_result 訊息（未核准／被停用／被政策拒絕／真的未設定），不再一律回「未設定；pass --mcp-config」。新增 `RefusalReason`（Denied／Disabled／Unapproved）與 `McpRefusals`，`McpSession` 持有 `refusals` 欄位；`check_server` 優先依拒絕原因回覆對應訊息，只有同時不在 refusals 與 config 才落入 strict 訊息或既有「未設定」提示。`session_load`／`resolve_mcp_config` 在啟動時計算 refusals，經 `register_mcp_tools` 傳入 `McpSession`；載入允許清單的伺服器經 `refusals.retain(|name, _| merged.get(name).is_none())` 後不保留於 refusals。嚴格訊息恢復單一 `\` 行尾續行，「被停用」訊息刪除「or approve it in interactive mode」，均符合合併單的 6 項必改。新增測試 `check_server_distinguishes_refusal_reasons`（agent）與 `d080_mcp_refusals`（CLI，已註冊 `tests/it/main.rs`），分別驗證四種訊息與 `serverCommand` 政策只擋命令相符的 local 伺服器。

REQ 對照：REQ-052（strict-mcp-config）行為未變（strict 訊息保留；非 strict 允許標準載入）；REQ-115（deniedMcpServers 被隱藏者不進允許清單）保留，並由本任務補足被停用／未核准的精確 tool_result 訊息；未發現牴觸驗收條件的改動。未改動 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、備份／暫存檔、衝突標記、憑證；`docs/notes/swe/D-080.md` 為任務說明檔，屬允許範圍。CI build／test／lint 門檻由腳本另判，本審查不代替。

備註：
- PR 說明與 swe 筆記註「測試結果：請於合併後貼回 run 編號與實際輸出」，本機未執行 quick_test.py；CLI 整合測試需真實 ommd 二進位與 python3 fake stdio 伺服器，合併後由 platform 貼回 CI run 編號。
- `oh-my-moda-agent` lib 測試既有編譯錯誤（`SessionRecord` 缺 `agent_provider`，PR #1063 修正，與本改動無關），本機 `check --lib` 不通過不算本 PR 缺陷；整合測試二進位可編譯。
- `d080_mcp_refusals.rs` 測試 (e) 註解提到「使用者層：X 用命令 B（log-b）」，但程式只寫入 project `.mcp.json`，`xb` 斷言為空對照，不影響判定。
- `session_load` 被 policy 隱藏的伺服器在 `considered` 與 merge 迴圈各呼叫一次 `hide_and_log`，可能重複印 stderr 提示，屬雜訊，不列為 FAIL，建議 swe 後續精簡。
- lead 審查的「暫緩合併」條文係舊分支狀態；6 項必改皆已併入 head 972658c91，不再阻礙。
