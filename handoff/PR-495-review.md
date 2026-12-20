**Task ID:** PR-495-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-016 的 PR #495（swe 分支 `SA-016-swe-20261965`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1cd1a884b88a089d55f48de4e71d1270fa11ab41
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-495/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-016 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-016-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-495/PR.diff | 453／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-495/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-495/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1cd1a884b88a089d55f48de4e71d1270fa11ab41`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-495-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1cd1a884b88a089d55f48de4e71d1270fa11ab41
**Review：** PASS

SA-016 對應 REQ-016 FR-016-01～06 與驗收檔 #1～#6：clap 新增 `-d, --debug [filter]`（num_args 0..=1、default_missing_value ""，無短旗標衝突）與 `--debug-file <path>`；`oh-my-moda-config::debug` 實作包含／排除過濾、混用時警告並退回全部類別（NFR-016-03）、`log_with` 延遲組字（NFR-016-04）、`--debug-file` 附加寫入並自動建立上層目錄、開檔失敗 exit 1；`apply_debug` 掛在 `main` 無條件呼叫的 `apply_config` 尾端，並把既有 classifier `DebugSink::File` 接到同一檔（簽章已核對相符）。startup／hooks（Hooks::new、matching、hook 結束碼）／mcp（pool 建立、啟動、失敗、連線）三類實際打點；`/debug` 同時提供互動 slash command（列入 /help）與 `-p "/debug"` 本地處理。依賴核對：hooks／mcp／agent crate 已依賴 oh-my-moda-config，workspace 有 chrono，`McpConfig::len／server_names` 與 `run_hook_command` 內 `command` 變數存在。錯誤未被吞掉（MCP 連線失敗記錄後原樣回傳）、無 unwrap 於使用者輸入、無刪除既有行為、未碰 scripts／hooks、無備份檔或憑證；crates/ 外僅 docs/notes/swe/SA-016.md 屬任務筆記。備註（非阻擋）：整合測試全用 `-p "/debug"` 在建立 Hooks／MCP pool 前即 exit，`[hooks]`／`[mcp]` 行的出現與過濾僅有 swe 實跑證據，需由 QA 以 `--print "test"` 重測驗收 #1～#3；hook 指令字串會原樣寫入偵錯行，若使用者把 token 內嵌在 hook command 中會被記錄（與 CC 行為一致）；`api`／model 類別未加，PR 已說明需另開拆檔單。
