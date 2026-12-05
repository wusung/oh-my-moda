# 功能說明

Claude Code 提供 **task-tracking 工具組**，讓模型把多步驟工作寫成明確的 checklist 並逐項更新狀態：

- **`TaskCreate` / `TaskGet` / `TaskUpdate` / `TaskList`** — 新版任務工具（建立、查詢單項、更新狀態、列出全部）。
- **`TodoWrite`** — 舊版單一工具（一次寫入整份 todos 陣列），僅在設定 `CLAUDE_CODE_ENABLE_TASKS=0` 時取代上述四個 Task 工具出現。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取，Task tool availability 節）；https://code.claude.com/docs/en/interactive-mode（2026-12-05 讀取，Task list 節）；https://code.claude.com/docs/en/agent-sdk/todo-tracking（2026-12-05 讀取）】

CC 行為要點：

- **預設可用性（v2.1.268 起）**：僅在 Opus 4.7、Sonnet 4.6、Haiku 4.5 及更早模型預設提供；其他模型（含 Claude Code 不識別的自訂 model ID，例如 LLM gateway 上的自訂名稱）一律**不提供**，除非 opt-in。
- **opt-in 方式**：① `CLAUDE_CODE_ENABLE_TODO_TOOLS=1`（所有模型可用）；② `--allowedTools` 指定某個工具名（如 `TaskCreate`）；③ `--tools` 列出（同時限制內建工具集）；④ SDK `allowedTools` / `tools`。
- **`CLAUDE_CODE_ENABLE_TASKS=0`**：改提供 `TodoWrite` 而非四個 Task 工具。
- **background sessions**（agent view）與 **cloud sessions**：不論模型一律提供。
- **subagent**：有 session 就有（不看 subagent 自己的模型）。**in-process agent team teammate**：同 session 有則 teammate 有。**split-pane teammate**（各自獨立行程）：繼承 session 的 `--tools` 清單與 deny 規則，**不**繼承 `--allowedTools`；`CLAUDE_CODE_ENABLE_TODO_TOOLS` 不隨 teammate 繼承，需以 `claude --settings '{"env":{"CLAUDE_CODE_ENABLE_TODO_TOOLS":"1"}}'` 形式傳入（teammate 會得到 `--settings` 的值）。
- **生命週期**：建立時 `pending` → 開始時 `in_progress` → 完成時 `completed`；`TaskUpdate` 設 `status: "deleted"` 可刪除項目。`TaskCreate` 輸入含 `subject`／`description`／`activeForm`，輸出為 `{ task: { id, subject } }`，**task id 由系統指派**（模型不可指定；串流中工具輸入不含 id，id 隨 `tool_result` 的 `tool_use_result` 回傳）。`TaskUpdate` 的 `taskId` 欄位容錯修復 `id`／`task_id`、`activeForm` 容錯修復 `active_form`（串流中的原始輸入不保證已修復）。
- **TUI 呈現**：`Ctrl+T` 切換 task list 顯示；最多同顯 5 項；空清單時 `Ctrl+T` 無可見效果；離開時展開則下次啟動（含 `--resume`/`--continue`）還原展開狀態；清單跨 context compaction 存活。
- **共享清單**：`CLAUDE_CODE_TASK_LIST_ID=<name>` → tasks 存於 `~/.claude/tasks/<name>/`，可跨 session 共用；未設則為 session 私有。
- **無障礙**：若沒有 task 工具，agent 以訊息方式與 agent team 協作，不維護共享清單。

# 使用者故事

作為 ommd 使用者，我希望模型在多步驟工作中維護一份可見、可追蹤的任務清單（開始／進行中／完成），我能以 `Ctrl+T` 隨時查看，且清單在 context 壓縮、resume session、甚至跨 session 共用後仍存在——而不是模型口頭說「繼續下一步」卻沒有任何可查核的狀態。

# 功能需求 (FR)

- FR-195-01（工具定義，四工具）：新增 `TaskCreate`（輸入 `{subject, description?, activeForm?}`；輸出 `{task:{id, subject}}`）、`TaskGet`（輸入 `{taskId}`；輸出完整 task）、`TaskUpdate`（輸入 `{taskId, status?, subject?, description?, activeForm?}`；`status` ∈ `pending|in_progress|completed|deleted`）、`TaskList`（無輸入；輸出全部未刪除 task 摘要）。task id 由系統指派且不重用。
- FR-195-02（TodoWrite 替代）：設定 `CLAUDE_CODE_ENABLE_TASKS=0` 時，改註冊 `TodoWrite`（輸入 `{todos: [{content, status, activeForm?}]}`，一次覆寫整份清單），不註冊四個 Task 工具。
- FR-195-03（預設可用性閘門）：僅當 session 模型屬「預設提供名單」（Opus 4.7／Sonnet 4.6／Haiku 4.5 或更早；以設定注入模型清單比對）時預設註冊；不識別的模型 ID 視為不提供。
- FR-195-04（opt-in 通道）：以下任一成立即註冊（模型不在預設名單時）：`CLAUDE_CODE_ENABLE_TODO_TOOLS=1`；`--allowedTools` 含任一 task 工具名；`--tools` 含任一 task 工具名；（SDK 層）allowedTools／tools 含之。opt-in 的優先序不影響 deny 規則：deny 仍然移除。
- FR-195-05（例外環境）：background sessions 與 cloud sessions 一律註冊（不論模型、不論旗標）。
- FR-195-06（subagent／agent team 繼承）：subagent 與 in-process teammate 繼承 session 的 task 工具集（不看自身模型）；split-pane teammate（獨立行程）繼承 `--tools` 與 deny 規則、不繼承 `--allowedTools`；`CLAUDE_CODE_ENABLE_TODO_TOOLS` 不隨 teammate 繼承，文件化 `--settings '{"env":{...}}'` 傳遞法。
- FR-195-07（持久化）：task 清單存於 session 狀態（或 `CLAUDE_CODE_TASK_LIST_ID=<name>` 指定的 `~/.claude/tasks/<name>/`）；跨 context compaction 存活；`--resume`／`--continue` 還原；共享目錄的寫入須原子（tmp+rename）並避免 lost update（鎖或 CAS）。
- FR-195-08（TUI）：`Ctrl+T` 切換 task list 顯示／隱藏；最多同顯 5 項（超過時顯示進行中的優先）；空清單時切換無效果；展開狀態跨 resume 還原；指示符區分 pending／in_progress／completed。
- FR-195-09（權限）：task 工具不觸發權限提示（無外部副作用）；可被 `--disallowedTools`／deny 規則移除；不進入 `--dangerously-skip-permissions` 的特殊處理（無副作用故無需跳過）。
- FR-195-10（輸入容錯）：`TaskUpdate` 接受並正規化 `id`／`task_id` → `taskId`、`active_form` → `activeForm`（對齊 CC 的 stream 修復行為；文件化）。

# 非功能需求

- NFR-195-01：工具定義 token 開銷計入 context；預設關閉（非預設模型）不增加 overhead。
- NFR-195-02：共享清單目錄的併發寫入不得損毀檔案（原子 rename）；損毀時工具回錯誤而非 panic，且不影響 session 繼續。
- NFR-195-03：task id 單調遞增（session 內）且不重用；刪除後 id 不可回收。
- NFR-195-04：`Ctrl+T` 切換無閃爍、< 50ms（純本地狀態）。

# 非目標（本 REQ 不做）

- agent teams 的完整實作（teammate spawn、split pane、訊息協議）——另有 REQ-006 系列；此處僅定義 task 工具在 team 情境的繼承規則。
- task 依賴圖／blocking 關係、task 指派給人員、任務優先序與估時。
- 跨機器同步 `~/.claude/tasks`（僅本機目錄語意）。
- `SDKTaskNotificationMessage`（背景任務通知的 SDK 事件型別）——屬 SDK 層，另行規格化。
- TodoWrite 的完整 schema 相容層以外行為（僅保證 `CLAUDE_CODE_ENABLE_TASKS=0` 路徑可用）。

# 驗收條件（可測試）

- AC-195-01：預設名單內模型（如設定注入的 `claude-sonnet-4-6`）→ session 工具清單含 `TaskCreate`；未列入名單的模型 → 不含；設 `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` 後出現。
- AC-195-02：`CLAUDE_CODE_ENABLE_TASKS=0` → 工具清單含 `TodoWrite`、不含四個 Task 工具；`TodoWrite({todos:[...]})` 覆寫清單、`TaskList` 等價查詢可見。
- AC-195-03：`TaskCreate({subject:"a"})` → 回傳 `task.id`；`TaskUpdate({taskId, status:"in_progress"})` → `TaskList` 顯示為進行中；`status:"completed"` → 標記完成；`status:"deleted"` → 自清單消失。
- AC-195-04：`TaskUpdate({id: "x", active_form: "做 x"})` → 正規化為 `taskId`／`activeForm`（或明確錯誤，文件擇一；ommd 採正規化）。
- AC-195-05：`--tools "Read,Grep"` → 無 task 工具；`--allowedTools TaskCreate`（非預設模型）→ 僅 Task 系列出現。
- AC-195-06：compaction 後（觸發 `/compact`）清單內容不變；`--resume` 後 `Ctrl+T` 展開狀態與 compaction 前一致。
- AC-195-07：`CLAUDE_CODE_TASK_LIST_ID=proj` 啟動兩個 session，A 建 task、B `TaskList` 看得到同一 id。
- AC-195-08：deny 規則 `TaskCreate` → 工具不註冊；未設任何規則 → 不提示權限。
- AC-195-09：TUI：建立 7 個 task → `Ctrl+T` 最多顯示 5 項且進行中優先；空清單按 `Ctrl+T` 無變化。

# 開放問題

- OQ-1【PM】：ommd（moda 供應）哪些模型對應「預設提供」名單？moda 供應的模型 ID 與 CC 名單不可能一致，是否一律預設開啟（ommd 無「舊模型不礙事」的包袱），或沿用名單機制由設定注入？建議：ommd 預設全部開啟（工具成本低、行為可由 PM/Lead 裁決），`CLAUDE_CODE_ENABLE_TODO_TOOLS`/`ENABLE_TASKS` 語義保留。
- OQ-2【PM】：env 命名——沿用 `CLAUDE_CODE_ENABLE_TASKS` / `CLAUDE_CODE_ENABLE_TODO_TOOLS` / `CLAUDE_CODE_TASK_LIST_ID`（對齊 CC）或 ommd 化 `OMD_*`（REQ-184 原則）？建議沿用原名並文件化（工具名本來就與 CC 一致）。
- OQ-3【Lead】：共享清單路徑——沿用 `~/.claude/tasks/<name>/` 或 ommd 化 `~/.ommd/tasks/<name>/`？若採 ommd 化，跨 CC／ommd 的共享語義喪失（預期如此）。
- OQ-4【Lead】：model 預設名單的設定機制（settings key `taskTracking.models` vs 內建名單＋env 覆寫）；未知模型的預設（關，依 CC）。
- OQ-5【Lead】：task 狀態是否納入 session 持久化格式版本（transcript sidecar vs 現有 session store）；與 REQ-176 retention 的互動（已完成 task 是否隨 session 清理）。

# 相依

- REQ-001（工具框架）、REQ-016（`--tools`）、REQ-013（`--allowedTools`）、REQ-002／REQ-116（deny 規則）、REQ-010（session resume）、REQ-009（compaction）、REQ-177（session retention）、REQ-184（env 命名原則）、REQ-006／REQ-014（subagent／agent team 繼承規則）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/task.rs`（新）、`crates/oh-my-moda-config/src/permission_rules.rs`（移除僅為權限解析存在的 `todowrite` 假設或保留 token 對齊）、`crates/oh-my-moda-cli`（`Ctrl+T`、清單持久化、`~/.ommd/tasks`）。

# 建議里程碑

待 PM 裁決（建議 M3；依賴 TUI 清單視圖，可分兩階段：先工具＋持久化，後 TUI）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（Task tool availability 節：預設名單與 v2.1.268、opt-in 四方式、`CLAUDE_CODE_ENABLE_TASKS=0`→TodoWrite、background/cloud session 一律提供、subagent／in-process／split-pane teammate 繼承規則與 `--settings env` 傳遞法）、code.claude.com/docs/en/interactive-mode（Task list 節：Ctrl+T、最多 5 項、跨 resume 還原、compaction 存活、`CLAUDE_CODE_TASK_LIST_ID`→`~/.claude/tasks/<name>/`、2026-12-05 讀取）、code.claude.com/docs/en/agent-sdk/todo-tracking（生命週期 pending→in_progress→completed→deleted、`activeForm`、task id 由系統指派、`id`/`task_id`→`taskId` 與 `active_form`→`activeForm` 修復、SDK tool_use_result 取 id、2026-12-05 讀取）。ommd 現況：無任何 task-tracking 工具；`permission_rules.rs` 僅有權限解析用的 `todowrite` token 與 `TodoWrite(todo)` 測試樣本；無 TUI 清單視圖；無 `~/.claude/tasks` 或 `~/.ommd/tasks` 機制。
