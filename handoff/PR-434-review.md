**Task ID:** PR-434-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-036 的 PR #434（swe 分支 `D-036-swe-20261895`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bd34074c6300041b5dca6530156e028057804b3d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-434/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-036 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-434/PR.diff | 796／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-434/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-434/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bd34074c6300041b5dca6530156e028057804b3d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-434-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bd34074c6300041b5dca6530156e028057804b3d
**Review：** PASS

D-036 改動對齊交接單範圍 1～4 與 REQ-005 AC-005-02／03：新 crate oh-my-moda-mcp 依 command／args／env spawn、換行分隔 JSON-RPC 2.0，initialize（2025-06-18、clientInfo ommd）→ notifications/initialized，支援 tools/list、tools/call、resources/read；MCP_TIMEOUT（30000 ms）／MCP_TOOL_TIMEOUT（600000 ms）逾時錯誤含 server、method、環境變數名；stderr 以 piped 擷取不繼承；kill_on_drop；pool lazy spawn 每 session 一次，交握失敗不快取，程序結束回 not running 不重啟。tool/mcp.rs：isError true 轉工具錯誤、成功移除 isError、url-only 回 HTTP MCP transport not yet supported、list_servers 不變、allow-list 檢查仍在 transport 之前。依賴核對：McpServerEntry 欄位（command Option、args Vec、env BTreeMap、url Option）、McpConfig::get／Clone 存在，workspace tokio 為 full、tempfile 有定義，edition 2024 與其他 crate 一致。根目錄 Cargo.toml 只加 workspace member，屬任務必要；mcp_strict_test 改 alpha 指令避免測試真的跑 npx，理由正當。無 scripts／hooks 改動、無備份檔、無憑證、無使用者輸入 unwrap。非阻擋觀察（不影響判定）：pool.client 在 connect 期間持有整個 HashMap 鎖，某 server 交握卡住時其他 server 會被延後最多 MCP_TIMEOUT；請求在寫入中途逾時時可能留下半行而破壞後續 framing（極端情況）；loop_.rs 以字串判 is_error 的缺陷 lead 已另請 PM 登錄。
