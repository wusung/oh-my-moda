**Task ID:** PR-1216-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-361 的 PR #1216（swe 分支 `SA-361-swe-20262985`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0534559073f2256c9a6200444e75072922526ab6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-361 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-361-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/PR.diff | 429／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1216/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0534559073f2256c9a6200444e75072922526ab6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1216-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0534559073f2256c9a6200444e75072922526ab6
**Review：** PASS

SA-361（PR #1216，REQ-396 MCP headersHelper）：全部 Commit 1 範圍驗收條件均已對應到程式碼。`McpServerEntry.headers_helper` 字串欄位（serde default，非字串/空字串行為留待 Commit 2 警告）；`McpServer.source()` 回傳 User/Local/Project/Flag/Agent/Plugin 七來源；`headers_helper` 執行器以 `sensitive_tokio_command("sh")` 執行 `sh -c`、stdin 關閉、10 秒逾時以 killpg 終止整個行程群組、stdout 上限 64 KB、stderr 捨棄；`merge_headers` 同名標頭不分大小寫以 helper 為準（helper 大小寫為準），Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫。headers_helper/tests.rs 12 個單元測試與模組內容皆在 diff 內；command_guard D-280 已改用 sensitive_tokio_command，新增檔無 `tokio::process::Command::new`；`McpServer::new` 六處呼叫點、`Scope` 三處 match、`to_entry` 欄位複製皆已補齊；健檢測試已補 `headers_helper: None` 與 `McpSource::Flag`。CI 面：run 53164633624 D-280 1 通過，run 53149437567 health 編譯修正已隨此次重推重驗；build/test/lint 最終結果由合併腳本另行判定，本審查不重複執行建置。automatic checks 無巢狀重複目錄、備份暫存檔、衝突標記、scripts/ hooks / .claude / .github / AGENTS.md 變更、憑證；handoff/ 無變更；僅 crates/ 與 docs/notes/swe/SA-361.md。

**備註：**
- `McpServer::inline()` 不再呼叫 `mark_flag()`：代理內嵌伺服器在 `start_and_wait` 啟動等待上限上與 `--mcp-config` 伺服器分開（2 秒而非 startup 上限），改以 `McpSource::Agent` 標記，屬「來源標記」重構的設計取捨，非明顯正確性缺陷。
- `headers_helper` 模組此批次尚無連線流程呼叫點（執行器尚未接入建連與 `.mcp.json`/local 資料夾信任、核准/拒絕清單先決檢查 FR-396-06、07、AC-396-02／03），僅供單元測試呼叫；接入預計後續批次，與合併單「Commit 1 範圍」一致，不列為 FAIL。
- 不確定項以上述備註列明，不列為 FAIL，判定維持 PASS。
