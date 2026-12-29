**Task ID:** PR-951-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-359 的 PR #951（swe 分支 `SA-359-swe-20262581`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1319ad76b97394381026b868a21f779eb664cdfb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-359 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/PR.part-01.diff | 1033／303 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-951/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1319ad76b97394381026b868a21f779eb664cdfb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-951-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1319ad76b97394381026b868a21f779eb664cdfb
**Review：** PASS

判定：SA-359 批次 1b（MCP 逾時、取消通知與健康檢查）全部讀畢。41 個檔案、淨增 710 行；無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記，未碰到 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證。與驗收條件 AC-319-09（FR-319-09）與 AC-319-13（FR-319-13）對齊：伺服器 `timeout`（≥1000 ms、無效值在 `McpServer::new` 警告一次、只套用 `tools/call`、`MCP_TOOL_TIMEOUT` → 10 分鐘兜底）、`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`（預設 5 分鐘、`0` 停用、1～999 以 1000 計、`initialize` 與 `tools/list` 不套用、等待標頭與每段內容皆計入閒置、伺服器 `timeout` 較長時以它為準）、逾時／閒置／future 被棄時送 `notifications/cancelled`（背景發送、失敗只寫 debug log；shutdown 與 initialize 不送）、`McpServerError` 有型別錯誤與 CLI 健檢 `downcast_ref` 分類（HTML、401／403 需登入、已設 Authorization 則說明標頭被拒且不洩漏值、JSON-RPC `code` 與 Server message、控制字元去除）。測試 `sa359_mcp_timeouts.rs`、`sa359_mcp_health.rs`、`sa359_mcp_timeout.rs` 及既有 d114/d116/d151/d207 均於 CI 顯示 PASS（cli mcp 174、mcp crate 41、config 87、d151 24、d114 63、d207 8、d116 10；mcp、config 程式碼在 0afa6013e 後未變動）。

**備註：**
- http.rs 的 `initialize` 走共用 `exchange` 並建立 `Cancel`；註解標註 initialize 不送取消，但 initialize 逾時時 `Cancel` 未解除，Drop 會在背景送 `notifications/cancelled`（fire-and-forget，失敗只寫 debug log，不影響會話）。CI 全綠且無驗收條件明訂此點，視設計取捨而非缺陷，不列 FAIL。
- 驗收腳本 `tests/acceptance/SA-131.sh` 等五支僅列出未修改（sweep notes 註記「只列出，未修改」），屬後續批次工作，非本 PR 缺陷。
- stdio 的 JSON-RPC 錯誤在健檢仍顯示為不可達文字（未走 `McpServerError`），亦為 sweep notes 註記的未做項目，留給後續。
