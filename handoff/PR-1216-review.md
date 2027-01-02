**Task ID:** PR-1216-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-361 的 PR #1216（swe 分支 `SA-361-swe-20262985`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6f268f3fd313a50ac202d63c67645e59398fe5f7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-361 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-361-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/PR.diff | 439／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6f268f3fd313a50ac202d63c67645e59398fe5f7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1216-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6f268f3fd313a50ac202d63c67645e59398fe5f7
**Review：** PASS

判定依據：PR #1216（SA-361-swe-20262985）僅含 crates/ 與 docs/notes/ 變更，已還原 handoff/，無 crates/ 外 .rs、無備份暫存檔、無衝突標記、無憑證；scripts/callsites.json 為預期變更（headers_helper 行程啟動入口登入 spawn allow-list，1 次、附理由）。`McpServer::new` 6 處呼叫點與 `health::check` 3 處呼叫點皆同步更新為新簽章；`McpServerConfig` 結構體直接量均用 `..Default::default()` 或在 diff 內補 `headers_helper: None`；`Scope` 只有 Local/User/Project 三種，get.rs 與 list.rs 的 match exhaustive。`McpServerEntry` / `McpServerConfig` 新增 `headers_helper: Option<String>`（`#[serde(default)]`），`source` 欄位與 `source()` getter 正確對應 User/Local/Project/Flag/Agent/Plugin。`headers_helper.rs` 以 `sensitive_tokio_command("sh")` 執行（符合 D-280，不新增 command_guard 例外），stdin 關閉、10 秒逾時 `killpg` 整個程序群組、stdout 上限 64 KB、stderr 捨捨；`merge_headers` 不分大小寫以 helper 為準，Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫。CI：`oh-my-moda-mcp --lib` 86 通過／0 失敗（含新增 12 筆 headers_helper 單元測試）、callsite_lint 與 module_lint 本機 OK。上述符合 merge 單所列 Commit 1 驗收條件與 REQ-396 代碼層需求（FR-396-01/02/03、FR-396-09/10 等）。

**備註：**
- `McpServerEntry.headers_helper` 對非字串/空字串值：缺失時 serde 給 None，空字串會成 Some("")，FR-396-01「忽略並警告一次」的警告邏輯明確留待 Commit 2（merge 單已註明），不列為本批次 FAIL。
- `merge_headers` 對保留字標頭目前靜默略過，未印出僅含標頭名稱的警告，同 FR-396-03 留待 Commit 2。
- `headers_helper` 模組尚未接入 connection/health 實際執行（健檢端共用執行器），屬後續 wiring 工作，非本 PR 缺陷。
- `helper_timeout` 單元測試依 10 秒逾時邊界（>=9s、<20s），有輕微 flakiness 風險，但 CI 已顯示 PASS，不得以測試可能失敗為 FAIL 理由。
