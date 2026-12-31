**Task ID:** PR-951-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-359 的 PR #951（swe 分支 `SA-359-swe-20262581`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 23cd0564ccabac4657ed94c0fc20ae1f7a7c6c63
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-359 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/PR.part-01.diff | 1067／310 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `23cd0564ccabac4657ed94c0fc20ae1f7a7c6c63`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-951-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 23cd0564ccabac4657ed94c0fc20ae1f7a7c6c63
**Review：** PASS

SA-359（PR #951，批次 1b）：實作符合 REQ-319 與交接單 AC。FR-319-09 的伺服器 `timeout`（≥1000 ms、無效值忽略並僅警告一次、只套用於 tools/call）、`MCP_TOOL_TIMEOUT`、10 分鐘兜底，以及閒置上限（`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`，預設 5 分鐘，0 停用，1～999 以 1000 計，伺服器 timeout 較長時以它為準，等待回應標頭亦計入閒置，無固定 60 秒上限）在 `oh-my-moda-config/src/mcp.rs`、`oh-my-moda-mcp/src/{timeouts,http,idle,cancel,response,client,connection}.rs` 實作；逾時／閒置／future 被丟棄時在背景送 `notifications/cancelled`，shutdown 與 initialize 不送（`http/cancel.rs`，NFR-319-04）；錯誤補「結果不明」說明（`outcome.rs`，HTTP／stdio 共用）。FR-319-13／FR-319-17：`mcp list`／`mcp get` 健康檢查改用 `McpClient::connect`，5 秒上限，完成 `initialize` 與 `notifications/initialized` 才算可達，HTML 不可達，401 或未設 `Authorization` 的 403 顯示「需要登入（HTTP 401）」，設定了 `Authorization` 仍被拒則說明標頭被拒且不洩漏設定值，JSON-RPC 錯誤顯示 `code` 與 Server message（`commands/mcp/health.rs` 的 `classify`）；stdio 健檢同樣要求完成交握，檢查後子行程不殘留。新增測試 `sa359_mcp_timeouts.rs`（12 支，對應 AC-319-09 所列全部名稱）、`sa359_mcp_health.rs`（11 支，對應 AC-319-13：正常、HTML、401 有無 Authorization、JSON-RPC 錯誤、400 JSON-RPC 與純文字對照、逾時、未核准不連線、stdio 不殘留、stderr 控制字元去除）、`sa359_mcp_timeout.rs`（2 支）；既有 `d114`/`d116`/`d151`/`d207` 測試已同步「只計 initialize 的連線次數」與每個請求攜帶展開後標頭值。CI：`oh-my-moda-mcp` 41、`oh-my-moda-config --lib mcp` 87、`oh-my-moda-cli mcp` 174、`d151_`/`d114_`/`d207_`、`sa047_`、`real_shell`、`sa104_` 於相關 head 均已 PASS；本 PR 不改 scripts/hooks/.claude/.github/AGENTS.md，無巢狀重複目錄、備份暫存檔、衝突標記或憑證外洩。

備註：
- PR 順帶修三個偶發失敗測試（sa047 綁定埠可能被搶佔、real_shell sudo 完整路徑與隨機後綴含 `rm`、sa104 背景行程存活判斷），皆只改測試、不改產品碼，CI 已綠。
- 驗收腳本 `tests/acceptance/SA-131.sh`、`SA-086.sh`、`D-207.sh`、`D-151.sh`、`D-116.sh` 僅列出未修改，留給後續批次。
- stdio 的 JSON-RPC 錯誤在健康檢查仍以不可達文字顯示，未走 `McpServerError`；「標頭等待 60 秒」AC 以短閒置上限驗證，未實際等待 70 秒；上述兩項為交接單「1b 未做」已列明，不阻礙本 PR 合入。
