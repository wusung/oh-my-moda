# REQ-300：同一回覆的唯讀工具呼叫並行執行

**狀態：** 已採用（PM，2026-12-23），OQ 已裁決。**任務：** SA-326（合併執行路徑）、SA-327（FR-300-02 (a)(c)）、SA-328（(b)(d)）。
**相關：** REQ-304（唯讀 Bash 判定，D-172）、REQ-004（hooks）、REQ-153（權限）、REQ-196（回合上限與無進展偵測）、REQ-200（工具顯示）、REQ-250（工具清單）、REQ-287（MCP 工具）、REQ-006（subagent）。

# 功能描述
模型在一次回覆中送出多個工具呼叫時，唯讀工具同時執行，會改變狀態的工具依序執行。多檔讀取與搜尋的等待時間由「總和」降為「最慢的一個」。

# 現況（ommd）
讀碼（2026-12-23）：`crates/oh-my-moda-agent/src/loop_.rs` 的 `run`（756 行起）與 `run_streaming`（893 行起）都以 `for tool_call in generation.tool_calls` 逐一等待，沒有任何並行；唯讀工具也一樣。程式中的 `is_readonly_tool` 只用於 plan 模式。

# Claude Code 行為
**文件：**
- https://code.claude.com/docs/en/agent-sdk/agent-loop 「Parallel tool execution」：`Read`、`Glob`、`Grep` 與標示唯讀的 MCP 工具可並行；`Edit`、`Write`、`Bash` 依序。
- https://code.claude.com/docs/en/mcp ：`readOnlyHint` 的工具與其他唯讀呼叫並行。
- https://code.claude.com/docs/en/env-vars ：`CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY` 為同一回覆中同時執行的上限；未設時沒有上限（v2.1.348 起）。

**實測：** CC 2.1.356，2026-12-23，隔離 HOME、假金鑰、斷網、本機 stub 一次回傳多個工具呼叫。C1～C7、C10～C12 以 PreToolUse hook 各停 1.5 秒並記錄起訖時間；C8、C9 由命令自己記錄。

| # | 同一回覆的呼叫 | 結果 |
|---|---|---|
| C1 | Read ×3 | 同時執行 |
| C2 | Write ×2（不同檔案） | 依序 |
| C3 | Read a、Write、Read b、Read c | Read a 完成 → Write 完成 → Read b 與 c 同時 |
| C4 | Bash `cat` ×2 | 同時執行（與文件「Bash 依序」不同：唯讀命令會並行） |
| C5 | Bash `cat`、Read | 同時執行 |
| C6 | Agent ×2 | 同時啟動 |
| C7 | Read ×3，上限設 1／設 2 | 1：依序；2：前兩個同時，第三個等前面完成 |
| C8 | 寫檔的 Bash ×3 | 依序 |
| C9 | Bash `exit 3`，之後兩個寫檔 Bash | 第一個回報錯誤，後兩個照常執行 |
| C10 | Bash `cat 不存在的檔`、Bash `cat`、Read 並行 | 失敗的只影響自己，其他照常完成 |
| C11 | MCP 工具 ×2，`readOnlyHint: true` | 同時執行 |
| C12 | MCP 工具 ×2，沒有標示 | 依序 |

每個呼叫都有一筆結果，且都在下一次請求之前完成。多次測試中，並行的結果依完成先後排列，不一定是呼叫順序。

**未證實：** 並行中有多個工具需要詢問時的畫面順序；Esc 中斷並行批次時各呼叫的結果文字。

# 功能需求（FR）
- **FR-300-01 分批**：依呼叫順序掃描，連續的可並行呼叫合成一批同時執行；其他呼叫各自單獨執行。前一批全部完成後才開始下一批，不得為了並行而調換順序（C3）。
- **FR-300-02 可並行的工具**：
  - (a) Read、Glob、Grep、WebFetch、`fs` 的讀取與列出操作；
  - (b) Bash 命令經 REQ-304 FR-304-01 的判定函式判定為唯讀者。無法判定時視為不可並行。ommd 目前沒有這項判定，須等 D-172；
  - (c) MCP 工具的 `annotations.readOnlyHint` 為 `true`；未標示或不是布林值時依序。此標示由伺服器自行宣告，**只決定能否並行，不影響權限判定**：需要詢問或被 deny 的 MCP 工具照常處理；
  - (d) Agent。以 `isolation` 或工作目錄切換影響全程序狀態的情況除外，未隔離前依序執行；
  - (e) 其他工具一律依序。新增工具預設為不可並行，須明確宣告才並行；
  - (f) **以實際執行的參數判定**。PreToolUse hook 或 permission prompt tool 可用 `updatedInput` 改寫參數。改寫後不再是可並行的呼叫（例如 `cat a` 改成 `touch b`），必須等同批其他執行中的呼叫完成後單獨執行，其後的呼叫也等它完成。
- **FR-300-03 上限**：環境變數 `CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY` 為正整數時，同時執行的呼叫不超過該值；未設時沒有上限。`0`、負數、非數字視為未設並警告一次（ommd 自訂，CC 未測）。
- **FR-300-04 權限與 hook**：每個呼叫仍各自經過權限判定、PreToolUse、執行、PostToolUse，順序不變。權限判定結果不得因並行而改變。需要詢問的呼叫一次只顯示一個詢問，等待詢問時不影響同批已放行的呼叫（ommd 自訂）。
- **FR-300-05 錯誤隔離**：單一呼叫失敗、被拒或逾時，只有該呼叫的結果為錯誤，同批其他呼叫照常完成（C9、C10）。
- **FR-300-06 結果**：下一次請求必須含每個呼叫恰一筆結果，`tool_use_id` 正確對應。送出與存檔的順序依呼叫順序（ommd 自訂，使結果可重現；CC 依完成先後）。
- **FR-300-07 中斷**：中斷時停止同批所有執行中的呼叫，包括其子程序；尚未開始的不再執行。每個呼叫仍補上結果，恢復會話後的請求必須合法。
- **FR-300-12 批次中結束回合**（ommd 自訂，CC 未測）：同批某個呼叫要求結束整個回合時（hook 回傳 `continue: false`、`process_tool_call` 回傳錯誤、無進展偵測中止）：
  - 不再啟動尚未開始的呼叫，並停止執行中的呼叫，方式同 FR-300-07。
  - 已完成的呼叫保留真正的結果；觸發的呼叫記錄其原因；其餘各補一筆 `is_error` 結果，文字為 `Not completed: the turn was stopped by another tool call`。
  - 結束原因、結束碼與輸出和依序執行時相同。多個呼叫同時要求結束時，以呼叫順序最前者為準。
- **FR-300-08 無進展偵測與回合**：REQ-196 的偵測依呼叫順序計算，不受完成先後影響；一批並行仍算一個回合。
- **FR-300-09 顯示**：畫面上每個工具的標頭與自己的結果相連，不得交錯。`stream-json` 事件以 `tool_use_id` 對應。

# 非功能需求（NFR）
- NFR-300-01：並行執行的工具不得修改程序層級的狀態（目前目錄、環境變數）。
- NFR-300-02：`run` 與 `run_streaming` 使用同一份分批與執行程式碼，不各寫一份。
- NFR-300-03：每個工具的可並行宣告放在該工具自己的檔案，不在迴圈中以名稱列舉。

# 驗收條件（AC）
以本機 stub 一次回傳多個呼叫；PreToolUse hook 停 1.5 秒並記錄起訖。「同時」指時間區間重疊。
- AC-300-01：Read ×3 → 三段時間互相重疊；結果三筆，順序與呼叫相同。
- AC-300-02：Read、Write、Read、Read → Write 與任何一段都不重疊，且在第一個 Read 之後；最後兩個 Read 重疊。
- AC-300-03：Write ×2、寫檔的 Bash ×2 → 都不重疊。
- AC-300-04：上限設 `1` → Read ×3 都不重疊；設 `2` → 任何時刻最多兩個；設 `0`、`abc` → 三個重疊，警告恰一次。
- AC-300-05：Read 不存在的檔與兩個有效 Read → 一筆 `is_error`，兩筆正常。
- AC-300-06：deny 其中一個檔的 Read ×3 → 該筆為權限拒絕，其他兩筆正常。
- AC-300-07：stdio MCP 測試伺服器提供 `readOnlyHint: true` 與未標示的工具各一 → 前者 ×2 重疊，後者 ×2 不重疊。
- AC-300-12（SA-328）：Bash `cat` ×2 → 重疊；`cat a` 與 `cat $X`（REQ-304 無法判定，以 allow 規則放行）→ 不重疊。
- AC-300-13：Read ×3，PreToolUse hook 對第二個改寫為另一個有效路徑 → 三個仍重疊。SA-328 加測：Bash `cat a.txt` ×3，第二個改寫為 `touch z`（allow `Bash(touch *)`）→ 第二個與其他都不重疊。
- AC-300-14：Read ×3，第一個的 hook 立即回傳 `continue: false`，其餘 hook 停 3 秒 → 3 秒內結束回合；會話檔中三個呼叫各有一筆結果；`--continue` 後的請求合法。
- AC-300-15：`readOnlyHint: true` 的 MCP 工具沒有 allow 規則，`-p` → 仍被拒絕；加上 deny → 拒絕。
- AC-300-08（SA-328）：兩個 Agent 呼叫，stub 對子代理請求各延遲 2 秒 → 兩個子代理的請求時間重疊。
- AC-300-09：互動模式（pty）並行批次執行中按 Esc → 回到輸入；沒有殘留子程序；接著送出訊息，請求中每個 `tool_use` 都有對應結果。
- AC-300-10：`-p` 與互動模式都通過 AC-300-01、AC-300-02。
- AC-300-11：同一回覆送出三個相同的 Read → 無進展偵測的判定與依序執行時相同。

# 不做
- 串流中途提早執行（模型尚未送完就開始）。
- `PostToolBatch` hook。

# 已裁決（PM，2026-12-23）
- **OQ-1**：結果依呼叫順序送出與存檔（FR-300-06）。CC 依完成先後。
- **OQ-2**：分階段。SA-326 合併兩條執行路徑；SA-327 做 (a)(c)；SA-328 做 (b)(d)，(b) 另等 D-172。Agent 並行前須先隔離會改變程序目前目錄的情況（EnterWorktree 使用 `set_current_dir`）。

# 建議里程碑
開放線，P2，L。先完成兩條執行路徑的合併（NFR-300-02），再加並行；`loop_.rs` 已超過檔案上限，新程式放新檔。

# 變更紀錄
- 2026-12-23：初版。來源：官方文件巡檢（README「待下輪查證」的 `CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY`）與 CC 2.1.356 實測。
- 2026-12-23：PM 採用並裁決 OQ-1、OQ-2。FR-300-02 (b) 改為依賴 REQ-304，補 (c) 的權限說明與 (f)；新增 FR-300-12、AC-300-12～15。
