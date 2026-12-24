**Task ID:** PR-775-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-095 的 PR #775（swe 分支 `D-095-swe-20262381`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1e4d29b3249c095fdd7e11c027939cfae0d6384a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-775/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-095 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-095-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-775/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-775/PR.part-01.diff | 1637／352 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-775/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-775/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1e4d29b3249c095fdd7e11c027939cfae0d6384a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-775-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1e4d29b3249c095fdd7e11c027939cfae0d6384a
**Review：** PASS

審查方式：讀完兩份 diff、checks.md、files.txt、D-095 交接單與 REQ-189 的 FR／AC，並對照該分支 worktree 的原始碼追蹤判定、詢問與執行路徑。只讀，沒有執行測試；測試結果以 CI 與 swe 的回報為準。backlog 的 D-095、D-144 列因單行過長未能讀出，範圍以交接單所列為準。

D-095：FR-189-13 的表與程式一致。建立、進入內部 worktree 免權限；外部 `path` 由 `Loss::always_ask` 歸為 `AlwaysAsk`，在 allow 規則、hook allow、bypassPermissions 之前判定，`--permission-prompts auto` 也不能代答；dontAsk 拒絕，auto 模式仍送分類器。核准內容傳入 `invoke_approved`，進入前重新解析，位置不同就拒絕。參數無效時 `loss` 回 `None`，由 `invoke` 回傳錯誤，不會建立或進入。裸名 deny `Agent` 才涵蓋四個 subagent 工具，ask、allow、`Agent(…)` 不擴大。

D-144：deny、ask 的 `*` 比對完整名稱並涵蓋 MCP；allow 的開放式 `*` 在載入時略過並警告，一般工具、Bash、檔案路徑、技能的判定程式再各擋一次，MCP allow 仍要求完整的 `mcp__<server>__`。`mcp__*` 的既有比對邏輯不變。

其他檢查：沒有改 scripts、hooks，沒有備份檔、巢狀目錄或憑證；crates 外的三個檔案是任務要求的筆記與 usage.md。既有測試期待值的變更與交接單所列相符。

不影響判定的事項：`settings.tools`／`--tools` 在 `cli/src/tools.rs` 的名稱清單沒有改用共用對照，swe 已在交接單說明；`dontAsk` 放行全部免權限工具、`deny ["Re*"]` 不限制 Bash 的 `cat`，兩項都已寫入 PR 說明，前者另寫入 usage.md。
