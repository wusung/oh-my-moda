**Task ID:** PR-1157-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-420-pr1b 的 PR #1157（swe 分支 `SA-420-pr1b-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3f35be9c351dcbc08e62edb42e21c3b8f3dc74a7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1157/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-420-pr1b | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-pr1b-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1157/PR.diff | 727／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1157/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1157/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3f35be9c351dcbc08e62edb42e21c3b8f3dc74a7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1157-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3f35be9c351dcbc08e62edb42e21c3b8f3dc74a7
**Review：** PASS

本 PR（SA-420-pr1b，5 個 commit）將 MCP 工具呼叫總時限從 600 秒改為 100,000,000 毫秒（僅 `tools/call`；`resources/read` 等維持 10 分鐘，`MCP_TOOL_TIMEOUT` 設定時兩者同更新），並新增 stdio 與 WebSocket 的 `tools/call` 閒置上限（stdio 預設 1,800,000 ms；伺服器 `timeout` 較長時以它為準；時間加法用 `checked_add` 避免溢位）。請求逾時或 future 被丟棄時，stdio 經 `Cancel` Drop 在背景送 `notifications/cancelled`，WebSocket 同樣；`initialize` 與 `server/discover` 不送取消；寫入改由獨立工作完成，不留半行；`shutdown` 對卡住的 stdin 鎖設 GRACE 上限並逕行結束子行程。測試新增 `sa420_mcp_cancel`（cli）、`stdio_cancel`、`stdio_idle`、`stdio_write`、`ws_cancel` 及 `silence`/`timeouts` 單元測試，並更新既存測試的 `McpTimeouts` 初始化；`docs/usage.md` 與 `docs/notes/swe/SA-420.md` 同步說明。

符合 REQ-406（SA-420）PM 裁決 OQ-2：100,000,000 ms 只用於 MCP 工具呼叫，其他 MCP 請求維持 10 分鐘；stdio 閒置逾時與總時限同一 PR 送入，避免無回應的 stdio 伺服器永久卡住。未碰到 scripts/hooks/.claude/.github/AGENTS.md、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 crates/ 外不可編譯的 .rs。

**備註：**
- docs/usage.md:4883 的「private-key」疑似憑證為既存行，本次 diff 變更 hunks 僅 1417–1452，未觸碰該行；非本 PR 缺陷，建議另立任務處理。
- ws.rs 的 `Cancel` 保護只排除了 `initialize`，未也排除 `server/discover`；`server/discover` 係 stdio 探機協定，WebSocket 不適用，不影響本判定。
- repo 未找到 head 3f35be9c351dcbc08e62edb42e21c3b8f3dc74a7 的 CI 產出，故未以「測試會失敗」作為任何 FAIL 理由；本判定亦無 FAIL 項。
