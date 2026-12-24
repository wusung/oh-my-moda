**Task ID:** PR-685-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-179 的 PR #685（swe 分支 `D-179-swe-20262295`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5d272511e9a10a83b8c328164cf107b1212e8326
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-685/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-179 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-179-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-685/PR.diff | 705／40 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-685/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-685/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5d272511e9a10a83b8c328164cf107b1212e8326`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-685-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5d272511e9a10a83b8c328164cf107b1212e8326
**Review：** PASS

摘要：靜態審查（讀完整 diff，並對照 worktree 原始碼；未執行測試）。改動符合 REQ-115 FR-115-13，AC-115-12～17 都有對應測試。

會話：MCP 清單只由 `resolve_mcp_config()` 產生，`-p`、互動、`ommd plugin` 三個註冊處都用這份清單。任一設定檔損毀時清單為空，且在 `load_for_session()` 之前返回，因此不詢問也不寫入 `.mcp.json` 核准。

子命令：`list`、`get` 損毀時不呼叫健康檢查；`login` 在連線前報錯。

損毀判定：非 managed 層的權限載入與 MCP 政策共用 `read_layer_file()`，權限的 fail-closed 行為與警告文字未變。`.json` 改為只認有效 JSON，與權限判定一致，docs/usage.md 已說明。

非阻擋備註：非 managed 層的斷掉符號連結，或上層目錄無權限時，沿用權限載入的 `Path::exists()`，視為不存在，MCP 仍會啟動。這符合 FR「與權限共用同一套判定」，swe 已在交接單列出請 lead 確認。外掛的 `mcpServers` 目前沒有載入程式，AC-115-14 的外掛案例沒有「正常時會啟動」的對照，PR 說明已註明。
