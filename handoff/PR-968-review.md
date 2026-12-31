**Task ID:** PR-968-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-316 的 PR #968（swe 分支 `SA-316-swe-20262608`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 81162c72026e8bc253cad7297d4361ee1488ae6d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-968/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-316 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-968/PR.diff | 1037／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-968/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-968/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `81162c72026e8bc253cad7297d4361ee1488ae6d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-968-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 81162c72026e8bc253cad7297d4361ee1488ae6d
**Review：** PASS

摘要：PR #968（SA-316，head 81162c72）只實作 allowedMcpServers 白名單與 deniedMcpServers 空主機修正，改動限 crates/oh-my-moda-config/src/denied_mcp{,/allowed,/allowed/url_value,/url_match}、mcp_expand.rs、oh-my-moda-cli/src/commands/mcp/config.rs 與其整合測試，以及 docs/usage.md、docs/notes/swe/SA-316.md；無 scripts／hooks／.claude／.github／AGENTS.md 變動，無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證，與 files.txt / checks.md 自動檢查一致。合併單記錄的 CI 於同一 head 全部 PASS（denied_mcp 42、mcp_expand 9、sa316_ 16、denied_mcp/d179_ 8、d151_ 24、d094_ 2）。

與 REQ-295（全部 FR／AC）、REQ-115 AC-115-18 與合併單驗收條件逐條核訂：
- 未設定不限制、空陣列全封鎖、各層取聯集（AC-295-01/02）：AllowedMcpServers 以 None 代表未設定、Some(空陣列) 代表全封鎖；from_layers() 合併各層清單。
- 依伺服器類型比對、有類型項目時不退回 serverName（AC-295-02/03/12）：permits() 依 transport 過濾 Url／Command 規則，typed 為空時才比對名稱；無效項目不回落名稱。
- 先黑名單後白名單（AC-295-04、FR-295-04）：hide_and_log() 先以 hidden_reason() 檢查黑名單，再檢查 permits()。
- managed-only 與信任資料夾（AC-295-05/10、FR-295-03/11）：managed_only() 僅 managed 層生效；project／local 未信任時忽略清單，但仍執行格式檢查；managed 僅設開關無白名單時 debug log 記「MCP servers are not restricted」。
- 變數僅來自 managed env 與啟動環境；`:-` 預設值視字面值；多個變數逐一檢查、任一失效整項無效；debug log 僅記錄變數名稱不記錄值（AC-295-06/07/11、FR-295-06）：PolicyEnv.get() 不查使用者／專案層；expand_pieces() 不使用 fallback；url_value::join_checked() 對每個 env 片段執行 fits() 段落檢查；log_ignored() 僅寫變數名稱。
- mcp add / add-json：新增前以 check_addable() 檢查白名單，不符合則 bail（結束碼 1、不寫入設定檔；AC-295-08/09、FR-295-09）。
- 格式錯誤指出檔案路徑與索引，不視為未設定（AC-295-09、FR-295-10）：parse_list()/parse_entry() 錯誤含 layer、path 與 idx；被忽略的來源仍先解析格式。
- 白名單不忽略結尾 `/` 與查詢字串，黑名單維持寬鬆（AC-295-13、FR-295-05）：url_allows() 使用 path_allows()，url_matches() 維持 path_matches()。
- 黑名單空主機擋下該 scheme 全部主機（AC-115-18）：url_match 對預設 port scheme 將 `https:///*` 的多餘前導 '/' 移除，主機解析為 `*`；與之相反的舊測試 empty_host_matches_nothing_real 已刪除。

備註：
- 本 tab 僅執行靜態審查，不自行建置／執行測試；測試結果以上述合併單記錄的 GitHub quick_test 執行為準。
- 文件以 worktree 根目錄 docs/usage.md 為準（開發筆記 SA-316.md 載明同一說明）。
