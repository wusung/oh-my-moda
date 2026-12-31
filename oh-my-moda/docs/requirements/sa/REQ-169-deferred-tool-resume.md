# 功能描述

為 ommd 的 `PreToolUse` hook 新增 `permissionDecision: "defer"` 決策：**headless（`-p`）會話可在工具呼叫前暫停，由宿主（host）稍後以 `-p --resume`／`-p --continue` 恢復同一會話，hook 重新評估該工具呼叫後再決定執行與否**。

這是 hook 驅動的兩段式核准流程：第一階段 hook 回 `defer`（不執行工具、不詢問），第二階段恢復時同一 hook 回 `allow`（可附 `updatedInput`）或 `deny`，工具才真正執行或被拒絕。典型用途：宿主程式（CI、IDE、Agent SDK 型 wrapper）需要在工具執行前以自有 UI 收集使用者輸入（例如 `AskUserQuestion`），再把答案以 `updatedInput` 餵回。

現況（2026-12-05 實測 codebase）：ommd 的 `PreToolUse` hook 只解析 `deny`（`crates/oh-my-moda-hooks/src/hook.rs`），`defer`/`ask`/`allow` 皆被靜默忽略；`-p` 模式的 JSON 輸出（REQ-012 契約）無 `stop_reason`／`deferred_tool_use` 欄位；resume（REQ-010）不保留「等待 hook 決定的 pending tool call」。

# Claude Code 行為（含來源）

- **2.1.89（2026-04-01）**：`PreToolUse` hooks 新增 `"defer"` permission decision ——「headless sessions can pause at a tool call and resume with `-p --resume` to have the hook re-evaluate」。同一版本修復：`-p --resume` 在 deferred tool input 超過 64KB 或缺少 deferred marker 時 hang 住、`-p --continue` 無法 resume deferred tools。【來源: https://code.claude.com/docs/en/changelog（2026-12-05 讀取）】
- **2.1.239（2026-08-21）**：OpenTelemetry trace 修復——被 `PreToolUse` hook defer 的工具呼叫，恢復後歸入原 turn 的 trace，不再另開 trace。【來源: 同上】
- **2.1.319（2026-11-06）**：新增 `CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL=1`——resume 時 deferred 呼叫的工具不可用則直接丟棄；並修復 `claude -p --resume` 帶 prompt 時，因 MCP server 缺失而遺失 deferred tool call：現在 run 以 exit 1 結束、保留該 call、並拒絕之後的輸入。【來源: 同上；https://code.claude.com/docs/en/env-vars（2026-12-05 讀取）】
- **2.1.321（2026-11-09）**：修復某 hook 的 `defer` 先完成後，另一個 hook 的 `ask` 被弄丟且無法被尊重的問題。【來源: 同上】
- **2.1.328（2026-11-19）**：新增 `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME`——宿主可阻止 `claude -p --resume`／`--continue` 執行 hook 已 defer 的工具呼叫；官方說明全文：「Set to `1` to skip a deferred tool call when you resume or continue with `-p`. Claude can still repeat the call. Ignored in a settings `env` block. Requires Claude Code v2.1.328 or later」。【來源: https://code.claude.com/docs/en/changelog、https://code.claude.com/docs/en/env-vars（2026-12-05 讀取）】
- **hooks 參考文件（defer-a-tool-call-for-later 節，2026-12-05 讀取）**，逐字重點：
  - `"defer"` 讓 turn 結束以便日後恢復工具呼叫；**僅在非互動（`-p`）模式生效**；需要互動情境時（interactive），忽略並記錄 warning；同一 turn 有**多個工具呼叫**時，`defer` 被忽略並記錄 warning，工具照常走一般權限流程。
  - 決策優先序：`deny` > `defer` > `ask` > `allow`（多 hook 決策合併時）。
  - `"defer"` 時 `updatedInput` 被忽略；`permissionDecisionReason` 僅寫入 debug log（與 `allow` 同）。
  - 生效時：工具不執行；turn 以攜帶 `stop_reason: "tool_deferred"` 的 result 結束；pending tool call 留在 transcript；JSON result 含 `deferred_tool_use: { id, name, input }`。
  - 無 timeout、無重試上限；session 檔保留至 `cleanupPeriodDays`（預設 30 天）清掃。
  - `claude -p --resume <session-id>` 對同一 tool call 再次觸發 `PreToolUse`；hook 回 `allow`（可附 `updatedInput`）→ 工具執行；回 `deny` → 拒絕；可再回 `defer` → 繼續 pending。
  - resume **不還原任何其他已儲存的 permission 狀態**：以「全新 `claude -p` 會以何種 permission mode 啟動」為準，需 `--permission-mode`／`--dangerously-skip-permissions` 自行帶入；plan mode resume 需搭配 `--permission-prompt-tool`（v2.1.246+）。
  - resume 帶 prompt 且無工具錯誤時：Claude 回答該 prompt，**不執行** deferred call；hook 可再回 `defer`。建議在 hook 回 `allow`／`deny` 之前不要帶 prompt。
  - **deferred tool 在 resume 時不可用**（例如 MCP server 未連上）：hook **不觸發**；result 的 `stop_reason` 為 `"tool_deferred_unavailable"`，`deferred_tool_use` 指出工具名稱；此時送入的任何 prompt 不會到達 Claude，run 以 exit code 1 結束；call 保留 pending。設定 `CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL=1` 則丟棄該 call：Claude 收到一個錯誤 tool_result 並照常回答 prompt；run 先寫出 `tool_deferred_unavailable` result（`result` 欄空字串），再寫 Claude 的回答作為第二個 result；若該回答無錯誤則 exit 0；**未帶 prompt 時即使設了 drop 變數仍丟棄 call 且 exit 1**。
  - 來源：`https://code.claude.com/docs/en/hooks#defer-a-tool-call-for-later`、`https://code.claude.com/docs/en/hooks#resume-when-a-deferred-tool-is-unavailable`、`https://code.claude.com/docs/en/headless`（2026-12-05 讀取）。

# 使用者故事

作為以 `ommd -p` 建置 CI／IDE 外掛的整合方，我希望能在某個工具呼叫（例如 `AskUserQuestion`）前暫停會話、取得結構化請求、由自己的 UI 收集使用者輸入後，以 `ommd -p --resume <session-id>` 恢復會話並把答案交回 hook，讓 agent 接續執行，而不需要把 API key 暴露給中介層、也不需要輪詢 session 檔猜狀態。

# 功能需求 (FR)

- FR-169-01：ommd 的 `PreToolUse` hook 輸出 `hookSpecificOutput.permissionDecision: "defer"` 必須被解析（與既有 `deny` 同一解析路徑），大小寫不敏感（與 `deny` 一致）。
- FR-169-02：`defer` **僅在 `-p`（非互動）模式生效**；互動模式下出現 `defer` 決策時，忽略之、記錄 warning（附 hook 名稱與工具名稱），工具繼續走一般權限流程。
- FR-169-03：單一 turn 有**多個**待決工具呼叫時，`defer` 被忽略並記錄 warning；工具照一般權限流程執行。
- FR-169-04：`defer` 生效時，該工具**不執行**；turn 結束；pending tool call 以可被 resume 識別的形態持久化於 session transcript（標記為 deferred，含 `tool_use_id`／工具名／原始 input）。
- FR-169-05：`-p --output-format json` 的 result JSON 新增 `stop_reason` 與 `deferred_tool_use: { "id", "name", "input" }` 欄位；`stop_reason = "tool_deferred"` 時 `is_error=false`、exit 0。`--output-format stream-json` 的 final `result` 事件攜帶相同欄位。`text` 模式輸出固定一行說明（含 session id 與「以 `ommd -p --resume <id>` 恢復」提示），exit 0。
- FR-169-06：`-p --resume <id>` 與 `-p --continue` 恢復含 pending deferred call 的 session 時，該 tool call 重新觸發 `PreToolUse` hook（同一 `tool_use_id`、同一 `tool_input`）；hook 回 `allow` → 以（可被 `updatedInput` 改寫後的）input 執行並接續 turn；`deny` → 理由作為 tool_result 回灌；`ask` → `-p` 下拒絕；`defer` → 維持 pending；**無決定 → 走一般權限流程（allow 規則放行就執行）**。（CC 2.1.358 實測。ommd 若要「只有明確 `allow` 才執行」屬 ommd 自訂，待 PM 核准。）
- FR-169-07：resume 時**不還原**原 session 的 permission mode；resumed run 以新 run 的預設 permission mode 啟動，除非明確帶 `--permission-mode`（plan mode 另需 `--permission-prompt-tool`）。此行為必須寫入 `--help` 與 REQ-010 文件。
- FR-169-08：resume 時 deferred 呼叫的工具不在本 session 可用（例：其 MCP server 未連上）：`PreToolUse` **不觸發**；`--output-format json|stream-json` 輸出 `stop_reason: "tool_deferred_unavailable"`，`deferred_tool_use` 指名該工具；任何隨 resume 帶入的 prompt **不送達**模型；run 以 exit 1 結束；pending call 保留（可再次 resume 重試）。
- FR-169-09：環境變數 `CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL=1`：FR-169-08 情境改為丟棄 pending call——模型收到一個錯誤 tool_result（說明工具不可用）並正常回答隨附 prompt；result 先寫 `tool_deferred_unavailable`（`result` 欄為空字串），再寫 Claude 回答作為第二個 result 事件；該回答無錯誤則 exit 0；若 resume 未帶 prompt，仍丟棄 call 且 exit 1。
- FR-169-10：環境變數 `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME=1`：`-p --resume`／`--continue` 時**跳過** deferred call（不執行、不觸發 hook）；模型可自行重新發起同一工具呼叫（走全新 permission 流程）。此變數僅從真實環境讀取，**settings 的 `env` 區塊中的同名設定必須被忽略**。
- FR-169-11：hook 決策合併優先序定為 `deny` > `defer` > `ask` > `allow`（多 hooks、多決策時）；`defer` 時 hook 提供的 `updatedInput` 被忽略；`permissionDecisionReason`（含 allow/defer）僅寫入 `--debug` log，不得進入對話或 result JSON。
- FR-169-12：resume 帶 prompt 且 hook 回 `allow`／無決定且放行 → 先完成 deferred call 與該回合，再以 prompt 開新回合（兩個 `result`）。hook 回 `defer` → 先輸出 `tool_deferred` result，接著模型回答 prompt，該 call 以錯誤結果「[Tool result missing due to internal error]」收尾，**pending 消失**、之後無法恢復（CC 2.1.358 實測）。文件須明示收到決定前不要帶 prompt。
- FR-169-13：defer 不設等待逾時、不設重試上限；pending 狀態持久化於 session 檔，受 `cleanupPeriodDays`（預設 30 天）清掃機制約束（REQ-074／REQ-011 已定義之機制）；逾期 session 被清掃後 resume 視同一般 session 找不到之錯誤（exit 非零）。
- FR-169-14：ommd 實作不得引入 64KB 類硬性上限導致 hang；pending call 的 input 以原始 JSON 持久化，input 過大（≥ transcripts 容量上限）時於 hook 決策當下即報錯（exit 非零、明確訊息），不得留下半寫入狀態。
- FR-169-15：`--debug` log 必須涵蓋：defer 決策成立、互動模式忽略、多工具呼叫忽略、環境變數停用（FR-169-10 生效）、`tool_deferred_unavailable`、deferred call 被 DROP——每筆含 session id 與 tool_use_id；不得含 prompt、憑證、`updatedInput` 內容。
- FR-169-16：`ommd --help`、hooks 文件與 `hooks --help`（如存在）必須列出 `defer` 決策、FR-169-05 的 `stop_reason` 值與兩個環境變數（含「settings env 區塊無效」註記）。

# 非功能需求

- NFR-169-01：無 `defer` 決策的既有行為逐位元不變（deny/ask/allow 流程、exit code、輸出契約）；以 golden-file 測試鎖定。
- NFR-169-02：pending 標記必須可與一般未完成 tool_use 區分（transcript 中有明確 pending-deferred 標記），resume 載入器不得把它誤判為「已結束 turn 的孤兒 tool_use」而注入假 tool_result。
- NFR-169-03：debug log 與任何輸出不得包含 prompt、token、憑證、`updatedInput` 值（NFR-153-02 同級）。
- NFR-169-04：`defer` → resume → `allow` 全流程在 fake transport＋臨時 hook 腳本下可完整測試，不需網路。
- NFR-169-05：新 `stop_reason` 值不得破壞 REQ-012 既有消費者：`subtype` 語意不變；新增欄位為加法（additive）變更。

# 驗收條件（可測試）

- AC-169-01：`-p` + PreToolUse hook（script 回 `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"defer","permissionDecisionReason":"need input"}}`）+ mock transport 回一個 tool_use（如 `AskUserQuestion`）→ 工具未執行；session transcript 出現 deferred 標記；`--output-format json` 輸出 `stop_reason="tool_deferred"`、`deferred_tool_use.id/name/input` 與該 tool_use 一致；exit 0。
- AC-169-02：`--output-format stream-json`：final `result` 事件含相同 `stop_reason` 與 `deferred_tool_use`；`ommd -p --resume <id>` 後 hook 腳本改回 `allow`（帶 `updatedInput` 附答案）→ 工具以新 input 執行；transcript 出現 tool_result；會話正常結束。
- AC-169-03：互動模式同 hook → 忽略 defer、記錄 warning（debug log 可見）、工具走一般權限流程。
- AC-169-04：單 turn 模型回兩個 tool_use 且 hook 回 defer → 兩個呼叫都不被 defer（走一般流程），debug log 含忽略原因。
- AC-169-05：`-p --resume` 時 pending 的工具在本 session 不可用（mock：移除該工具/MCP server）→ 不觸發 PreToolUse、輸出 `stop_reason="tool_deferred_unavailable"`、exit 1、prompt 未送達模型（mock transport 零請求）、pending call 仍在 session 檔中。
- AC-169-06：同 AC-169-05 前提加 `CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL=1` → 模型收到含錯誤的 tool_result 並產出回答；輸出先 `tool_deferred_unavailable`（`result` 為空字串）後為模型回答；exit 0；session 中 pending 標記已清除。
- AC-169-07：`CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME=1 ommd -p --resume <id>` → 不執行 deferred call、hook 未觸發、模型可重新發起同名工具呼叫（mock transport 驗證第二次呼叫走全新權限流程）；同名設定寫入 settings `env` 區塊時行為不變（即被忽略，deferred call 照常觸發 hook）。
- AC-169-08：多 hook 同回合：`defer`+`deny` → deny 生效；`defer`+`ask`（兩種順序）→ `tool_deferred`；`defer`+`allow` → `tool_deferred`。即 `deny > defer > ask > allow`（與 FR-169-11 一致）。
- AC-169-09：resume 帶 prompt、hook 回 `defer`：模型回答該 prompt、deferred call 未執行；再次不帶 prompt `--resume` → 回報找不到 deferred marker、非零 exit。
- AC-169-10：resume 時 pending call 的 hook 回 `defer` 再次 → 再次輸出 `tool_deferred`（可重複）；直至 hook 回 `allow`/`deny` 才結束 pending。
- AC-169-11：pending session 被 `cleanupPeriodDays` 清掃後 `--resume` → 明確錯誤訊息與非零 exit（不得 hang、不得 panic）。
- AC-169-12：exit code／`--help`／文件含 `stop_reason=tool_deferred`、`CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL`、`CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME`（含「settings env 無效」）之說明；hooks 決策表列出 `deny > defer > ask > allow`。
- AC-169-13（回歸）：不設定任何 defer 相關 hook 的既有測試全綠（REQ-004/012/010/153 測試）；`deny` 行為不變。
- AC-169-14：defer 決策後 session 檔可被 `/resume` picker 列出且可正常載入；載入不把 pending tool_use 誤當孤兒而注入假 tool_result。

# 相依

- REQ-004-hooks（hooks 系統；`deny` 解析路徑所在 crate）、REQ-030-hooks（事件/輸出整合）
- REQ-010-session-resume（`--resume`／`--continue`、session 持久化）、REQ-012-non-interactive（`-p`、`--output-format` 契約、result envelope）
- REQ-153-permission-model（deny/ask/allow 矩陣；FR-169-11 優先序需與其矩陣一致化）、REQ-128-deny-instead-of-prompting（`denyInsteadOfPrompting` 與本 FR 正交：前者處理「將提示」的降級，本 REQ 處理 hook 主動暫停）、REQ-137-hook-onfailure-block（hook 失敗語義）
- REQ-074-checkpointing-rewind、REQ-011-config-layers（`cleanupPeriodDays`）
- REQ-162-otel-telemetry（若未來落地，deferred 工具恢復後的 span 歸屬需對齊 2.1.239 語意；本 REQ 不實作）

# 相關但不在本 REQ 範圍

- **`AskUserQuestion` 工具本身**：本 REQ 只定義 hook 暫停/恢復協議；AskUserQuestion 的 ommd 實作另案。
- **互動模式的暫停/恢復 UI**：`defer` 在互動模式被忽略（FR-169-02）；互動式提示/佇列 UI 屬 REQ-055-ish 範圍。
- **plan mode 下的 `--permission-prompt-tool` 完整語意**：僅宣告 resume 不還原 permission mode（FR-169-07），plan mode 恢復流程依 REQ-153。
- **MCP `defer_loading`／tool search 的 deferred tools**：名稱相近但屬不同機制（工具發現層），本 REQ 不涉及。
- **OTel trace 歸屬**（2.1.239 語意）：依賴 REQ-162，另案。
- **`CLAUDE_CODE_RESUME_INTERRUPTED_TURN`**：中斷回合的 resume 語意，獨立旗標。

# 建議里程碑

M3（PM 已於 2026-12-05 裁決：M3，不插 M2 佇列；現行 M2 佇列 SA-154 → SA-163 → SA-168）。依賴 REQ-010 session resume（SA-010 Redo 尚未交付，為排程前置）、REQ-004／REQ-030 hooks（SA-030 Done，deny 解析路徑所在）、REQ-012（已驗收）。派工前置：SA-010 Redo 落地＋OQ-3 實機探測報告（CC ≥2.1.89，建議 2.1.328+）；由 Lead 於 M3 排程；未滿足前不得派工。

# 裁決紀錄

- 2026-12-05（PM，handoff/SA-169-pm-ruling.md）：
  - **里程碑＝M3**，不插 M2 佇列。
  - **OQ-3 定案**：resume 重觸發 hook 時 `tool_use_id` 不變、payload 不新增 `is_resume` 或其他新欄位；hook 以「收到 PreToolUse＋當前 session 存在 pending deferred marker」辨識 resume 情境（ommd 內部狀態，不外洩至 hook payload）。驗證義務：實作前須以 CC 實機（≥2.1.89，建議 2.1.328+）探測工具；與本裁決矛盾時走變更控制修訂 REQ-169（PM 覆核），不得靜默偏離實作。
  - **暫行立場（非最終，實作前可帶新證據再提）**：OQ-1 維持 subtype=success＋stop_reason 區分；OQ-2 照抄 CC（resume 帶 prompt 時 Claude 回答 prompt、不執行 pending call，文件醒目標示「allow/deny 前勿帶 prompt」）；OQ-4 `num_turns` 含該 turn；OQ-5 rewind 至 defer 前 checkpoint 時 pending 標記報錯並要求先處理、不得靜默丟棄；OQ-6 `tool_deferred`→exit 0、`tool_deferred_unavailable`→exit 1，實作前以 CC 實機複核；OQ-7 驗收以 mock hook＋mock transport 為主。
  - **紅線**：defer 僅 `-p` 生效；settings `env` 不得啟用 `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME`（FR-169-10）；無逾時無重試上限；清掃後 resume＝not-found（非零 exit）；NFR-169-03 log 禁含 prompt／憑證／`updatedInput`；NFR-169-01 golden-file 鎖定。

# 開放問題

- OQ-1：`subtype` 是否應新增 `"tool_deferred"`，或維持 `success` 並僅以 `stop_reason` 區分？（CC 文件未載明 result.subtype；傾向維持 `success` + `stop_reason`，待實測 CC 或 PM 裁決。）
- OQ-2：resume 帶 prompt 且工具可用且 hook 回 `defer` 時，CC 讓 Claude「不帶 tool result 回答 prompt」（hooks 文件）；ommd 是否要照抄，或改為拒絕帶 prompt 的 resume（exit 非零＋明確訊息）？傾向照抄 CC，但需 PM 確認對 SDK 消費者的影響。
- OQ-3：✅ **已裁決（2026-12-05 PM）**：resume 重觸發 hook 時 `tool_use_id` 不變、payload 不新增任何新欄位；實作前須以 CC 實機（≥2.1.89，建議 2.1.328+）探測驗證，矛盾時走變更控制。見「裁決紀錄」。
- OQ-4：`defer` 的 turn 是否計入 `num_turns`／計費 usage？CC 未載明；ommd 傾向計 1 turn。
- OQ-5：pending deferred call 與 session fork／rewind（REQ-074）的交互：rewind 到 defer 之前的 checkpoint 時 pending 標記應丟棄還是報錯？傾向報錯並要求先處理 pending call，待裁決。
- OQ-6：ommd 目前的 `-p` exit code 慣例（成功 0／錯誤 1／用法 2）與 CC 在 `tool_deferred_unavailable` 時 exit 1 是否一致、`tool_deferred` 正常暫停是否 exit 0，需以 CC 實機或官方文件再確認（本 REQ 直接採文件敘述；如有出入以實測為準修訂）。
- OQ-7：`AskUserQuestion`（ommd 若已實作）是否作為本 REQ 的驗收載體之一；若尚未實作，驗收以 mock hook＋mock MCP 工具為準。

# 變更紀錄

- 2026-12-05：初版（SA，巡檢立案；來源：CC changelog 2.1.89／2.1.239／2.1.319／2.1.321／2.1.328；hooks／env-vars／headless 官方文件 2026-12-05 讀取）。
- 2026-12-05：PM 裁決（handoff/SA-169-pm-ruling.md）：里程碑 M3；OQ-3 定案（tool_use_id 不變、payload 不加欄位）；OQ-1/2/4/5/6/7 暫行立場；紅線列入裁決紀錄。

# CC 2.1.358 實測（sa 2027-01-01，`docs/architecture/SA-169/`）

`-p --output-format stream-json`、bwrap 斷網、loopback stub。

| 項目 | 結果 |
|---|---|
| 持久化 | 轉錄含未配對的 `tool_use`，加 `hook_deferred_tool` attachment：`toolUseID`、`toolName`、`toolInput`、`hookName`、`hookEvent`、`permissionMode` |
| 恢復時 payload | 同一 `tool_use_id` 與 `tool_input`，無額外欄位；用掉後再 `--resume`（不帶 prompt）→「No deferred tool marker found in the resumed session…」exit 1 |
| 暫停當下 | `Stop` hook **不觸發**；`continue:false`＋`defer` 與單純 `defer` 結果相同 |
| 恢復回合 | 工具結果後送「Continue from where you left off.」；`Stop` 在恢復回合結束時觸發 |
| 恢復時 `continue:false`＋`allow` | 工具仍執行、仍呼叫模型一次（附 stopped continuation 文字） |
| 無決定、無 allow 規則 | `-p` 下拒絕（needs approval） |
| `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME=1` 不帶 prompt | 「Input must be provided…」exit 1，**pending 保留**（之後不帶此變數可恢復執行） |
| 同上帶 prompt | 不觸發 `PreToolUse`；該 call 補「[Tool call interrupted: …outcome is unknown…]」；**pending 清除** |
| 工具被移除 | `--disallowedTools Bash`、`--tools Read` → `tool_deferred_unavailable`（`is_error: true`，不帶 prompt 時印兩個相同 result、exit 1）；`--disallowedTools "Bash(touch:*)"` 不算不可用：hook 觸發後被拒 |
| 不可用＋DROP＋prompt | 兩個 result（第一個 `is_error: true`、`result` 空），exit 0 |
| 子代理內回 `defer` | 工具不執行；子代理直接結束（「completed but returned no output」），父回合照常；子代理轉錄有 marker，**無可恢復入口** |
| `--no-session-persistence` | 之後 `--resume` →「No conversation found」 |
| 換 cwd 後 `--resume` | **在新目錄執行**；另送環境更新訊息 |
| 互動 `claude --resume` | 畫面顯示「settings hook deferred Bash／Resume with -p --resume to continue.」；不重觸發 `PreToolUse`、不執行；送新訊息後該 call 補錯誤結果 |

- 待裁決（lead／pm，皆為比 CC 嚴格的 ommd 自訂）：恢復時無決定是否執行；子代理內 `defer` 改為拒絕；換 cwd 拒絕執行。
- **PM 裁決（2027-01-01）：三項都照 CC，不另立 ommd 自訂。** 理由：恢復時 hook 重新觸發且 payload 含 `cwd`，執行仍由使用者的 hook 與權限規則決定；子代理內 `defer` 本來就不執行工具。`docs/usage.md` 寫明：hook 無決定時 allow 規則仍放行、換目錄恢復會在新目錄執行、收到決定前帶 prompt 且再次 `defer` 會遺失 pending。恢復時以**目前的**設定與工作目錄重跑全部權限檢查（lead、PM），不沿用暫停當時的判定。
- 未測：互動中下 `/resume` 指令、`-p --continue`、`updatedInput`。
- `num_turns` 在恢復回合出現 13～16 的異常值，原因不明，不列需求。

