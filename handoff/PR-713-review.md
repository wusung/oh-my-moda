**Task ID:** PR-713-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-207 的 PR #713（swe 分支 `D-207-swe-20262324`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b756e7096dd4943351e236f2e6d9bdb08459ee82
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-713/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-207 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-207-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-713/PR.diff | 506／74 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-713/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-713/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b756e7096dd4943351e236f2e6d9bdb08459ee82`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-713-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b756e7096dd4943351e236f2e6d9bdb08459ee82
**Review：** PASS

審查方式：讀完整份 diff，並對照 worktree 原始碼、REQ-115、REQ-066 與 backlog 的 D-207 列。本輪只讀，沒有執行測試；測試結果以 CI 為準。

核心修正正確。`McpTransport::resolve` 是唯一的類型判定，`ExpandedServer::command()`、`url()` 只在該類型會使用時回傳值。政策比對（`command_line()`）與實際啟動（`connection.rs` 的 `spawn`）用同一份結果，多寫 `url` 不再能避開 `serverCommand` 規則。`serverUrl` 規則改用 `configured_url()`，不論類型都隱藏，符合 PM 核准的範圍。

已排除的疑點：拿掉 `url().is_none()` 後，遠端伺服器的命令陣列為空，但空的 `serverCommand` 在載入時就報錯，不會誤中。scope 設定與 `--mcp-config` 都是 `type` 優先，沒有才讀舊鍵 `transport`。以 `rg` 盤點，沒有發現其他以 `url` 或 `command` 是否存在來決定類型的位置；剩下兩處只檢查兩者都沒有的無效設定。

驗收：N1～N5 在 `d207_mcp_server_type.rs` 都有對應測試，以標記檔與本機 stub 驗證；N1～N3 涵蓋 `-p` 與互動模式。N6 有一條斷言反轉（`ac115_08_server_command_exact_match`），原斷言就是本缺陷，且與 N1 矛盾，反轉合理。

行為變更（`--mcp-config` 開始讀 `type`、不認得的 `type` 不啟動、`add-json` 只有 `url` 時為 `http`、桌面版匯入保留 `headers`）已由 lead 接受、PM 同意，見 backlog，須寫進 changelog。

不擋合併的觀察：`--mcp-config` 條目的 `type` 或 `transport` 若不是字串（例如數字），整個檔案現在會解析失敗並報錯；原本會忽略。這屬於無效設定，與 scope 設定檔的 `type` 處理方式一致。
