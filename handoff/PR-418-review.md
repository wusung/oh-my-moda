**Task ID:** PR-418-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-124 的 PR #418（swe 分支 `SA-124-swe-20261881`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6115dd22a173e1b063eb0396e585adac172a2134
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-418/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-124 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-124-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-418/PR.diff | 405／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-418/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-418/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6115dd22a173e1b063eb0396e585adac172a2134`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-418-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6115dd22a173e1b063eb0396e585adac172a2134
**Review：** PASS

SA-124 摘要：新增 crates/oh-my-moda-config/src/denied_mcp.rs，`deniedMcpServers` 支援名稱型（只隱藏同名 server）與 URL 型（隱藏該 URL 下全部 server），兩種並存時都生效。URL 正規化只把 scheme／host 改小寫並去掉結尾 `/`，不做子網域推斷。managed／custom／user／project 四層取聯集，project 無法放寬 managed。OMMD_DEBUG 開啟時寫「hidden by policy」log，對應 FR-115-01/02/05/06/07 與 NFR-115-01/02/03。套用點經 Grep 確認：執行期載入 MCP server 只經過 setup.rs::resolve_mcp_config（app.rs:313、default.rs:153），`ommd mcp list/get/login` 只經過 config.rs::list_all，兩處都已過濾，符合 FR-115-03。main 上沒有既有的 deniedMcpServers 實作，不會讓舊設定失效。沒有改 scripts／hooks、沒有與任務無關的改動、沒有對使用者輸入 unwrap（`expect("len checked")` 前面已檢查長度）。引用的 `candidate_settings_paths`／`resolve_managed_settings`／`lookup_env`／`McpServerEntry.url`／`McpServerConfig.url` 都已確認存在，簽章也相符。單元測試與 e2e 測試涵蓋 AC-115-01～05 與格式錯誤的情況。另有兩點紀錄、不阻擋合併：(1) AC-115-01 字面寫的 `["name:example"]` 字串格式在本實作會被判為錯誤；REQ「開放問題」已註明鍵格式待確認，實作改用 Claude Code 官方的 `{"serverName"}`／`{"serverUrl"}` 物件格式，屬合理的解法，建議 SA 回頭更新 AC 文字。(2) 任一層（含 project 層 .claude/settings.json）的 deniedMcpServers 格式錯誤時，每次啟動 ommd 都會 exit 1（fail-closed）。這是 PR 明示的設計，但不受信任的 repo 可以藉此讓 ommd 無法啟動，lead 可再評估要不要把 project 層改成「警告後略過」。
