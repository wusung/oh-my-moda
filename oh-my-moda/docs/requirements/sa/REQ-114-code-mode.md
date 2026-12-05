# 功能描述
Code Mode 是一個實驗性模式：Claude 不再逐一發出工具呼叫，而是寫一段 JavaScript 程式，由 Claude Code 在會話中執行；該程式可在一步內：連續/平行呼叫多個工具、把前一個呼叫的結果餵給下一個、只回傳程式需要的輸出給模型。`REPL` 工具負責執行該程式。

# Claude Code 行為（含來源）
來源：`https://code.claude.com/docs/en/code-mode`（2026-12-05 擷取），Claude Code v2.1.323+。

- 性質：實驗性，預設關閉，可能在任一版本變更或移除；回饋走 `/feedback`。
- 啟用方式：`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1`（shell 或使用者 settings.json 的 `env`）。**專案層 settings 會被忽略**——clone 的 repo 無法替使用者開啟。`0` 一處為否決（即使其他處為 `1`）。managed settings 可設 `0` 全組織停用（MDM／server-managed settings／policy helper 的 `managedSettings` 物件需同步加入）。
- 首次啟用會要求確認（"Yes, turn on Code Mode"），之後每次會話頂部顯示 `Code Mode (experimental) is on · this session can be resumed only with Code Mode on`；否則顯示將於下次啟動生效。
- 需求：v2.1.323+；訂閱、Console 帳號或雲端供應商（Bedrock／Agent Platform／Foundry，需 v2.1.331+）；不支援 gateway 與 Claude for Government；不可用 HIPAA／zero-data-retention 組織；模型須為 Opus 5.5／Sonnet 5.5／Haiku 5.5／Fable 5.2；僅互動式終端機會話（不支援 VS Code panel、Desktop app、cloud sessions）；Windows 需 Git for Windows；原生建置。
- Provider/模型別名注意：Bedrock 上 `sonnet` 指向 Sonnet 5（非 5.5）；Agent Platform 的 `VERTEX_REGION_CLAUDE_5_5_SONNET` 環境變數；Foundry 預設 Sonnet 5.5；`--model default` 在模型不可用時可降級（auto mode 僅降至 auto 接受者）。
- 會話恢復：Code Mode 會話只能在 Code Mode 開啟時 `--resume`／`--continue`；關閉變數後拒絕恢復；非 Code Mode 會話開啟變數後仍可照常恢復。
- Agent teams：v2.1.326+ 可用；隊友在 in-process display mode 下以 Code Mode 執行（split panes 則不會）。
- Mods（hook 工具呼叫的 mod）：v2.1.327+ 可用。
- Telemetry：OTel events/metrics 開啟時需 v2.1.329+（`tool_decision`／`tool_result` 以 `tool_use_id` 以 `repl_` 或 `toolu_cc_` 前綴識別 code 內呼叫；auto mode classifier 裁決記在 `REPL` 的 `tool_decision` 上，不在各別呼叫上）；tracing 開啟需 v2.1.333+（呼叫位於 `claude_code.tool.execution` span 下）。
- Subagent：`tools` 清單需含 `REPL` 才會用 Code Mode。
- 權限：auto mode 下由 classifier 審查「程式碼本身」而非每次呼叫；其他模式逐呼叫提示。工具呼叫仍受 `Bash`/`MCP` 規則與 `PreToolUse` hook 管制；hook 比對器須涵蓋 `Grep`/`Glob`（code 預設可用且不經 Bash）。`Read(./secrets/**)` 型規則可擋路徑。
- `PreToolUse` hook、`ask` 規則作用於 code 內的呼叫；`REPL` 本身被 `ask` 時先確認整段 code。`/tasks` 可停止 Code Mode 啟動的背景項目。
- 長時間執行：等待模式 ≤ 10 分鐘後停止；轉 background 後最多 2 小時（v2.1.328 起等待時 permission prompt 所花時間不計入 10 分鐘）。
- 鉤子失敗語義（v2.1.329+，`command`/`http` hooks + `onFailure`）：未設 → 逾時拒絕、其他失敗放行至權限檢查；`"block"` → 一律拒絕；`"continue"` → 一律放行。
- 輸出檢查／遮蔽：`PostToolUse` hook 匹配 `REPL` 可讀 `tool_response`（`code`/`result`/`stdout`/`stderr`/`toolsUsed`，失敗時含 `error`；v2.1.331+ 有 `uncutOutputNote` 欄位可省略以移除長輸出路徑）並以 `updatedToolOutput` 回傳遮蔽副本；block 時須在同一 JSON 帶回副本，否則模型仍讀到原文；hook 崩潰時模型獲得原文。
- `UserPromptSubmit` hook 在 v2.1.328+ 不再收到 code 輸出（含 managed settings）；要檢查輸出請改用 `PostToolUse`。
- transcript 中以 collapsed **Code** 列顯示（`Ctrl+O` 展開）；子代理的 code 不出現在主會話此檢視。
- 不可用：Remote Control、Claude in Chrome、computer use、Desktop app／browser、背景 session、fork 為背景副本。

# 使用者故事
作為需要跨多檔重複套用同一修改的開發者，我希望 Claude 直接寫一段腳本一次完成所有步驟，減少逐次確認的往返，同時仍受我既有的權限規則、hooks 與稽核（OTel）約束。

# 功能需求 (FR)
- FR-114-01：系統必須實作 `REPL`（Code Mode）工具：接受模型產出的 JavaScript，於會話內執行，允許單次執行內平行/序列呼叫工具，並僅回傳程式指定的輸出給模型。
- FR-114-02：Code Mode 必須僅在 `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1` 時可用；專案層 settings 的同名變數必須被忽略；任一處設為 `0` 即停用。
- FR-114-03：首次啟用須顯式確認；頂部狀態列必須顯示 `Code Mode (experimental) is on` 或對應的停用/延後訊息。
- FR-114-04：Code Mode 會話必須與一般會話在恢復語義上區隔：未開 Code Mode 時拒絕 `--resume`/`--continue` 該會話；非 Code Mode 會話不受影響。
- FR-114-05：執行前確認（首次啟用的組織/會話）、停用方式、managed settings 全域停用語義，均須依官方文件實作。
- FR-114-06：權限：auto mode 由 classifier 審查整段程式碼；其他模式逐呼叫提示；`ask`/`deny` 規則與 `PreToolUse` hook（含 `REPL` 本身）須照常生效；code 內呼叫 `Grep`/`Glob` 不經 Bash 規則，文件須明示。
- FR-114-07：長時間執行：等待模式 10 分鐘上限（permission prompt 等待不計入，v2.1.328+）；轉背景後上限 2 小時；背景項出現於 `/tasks` 且可 `x` 停止。
- FR-114-08：Hook 失敗語義依 `onFailure`（`block`/`continue`/未設）實作；`PreToolUse` 未明確決定時依表（見來源文件 "Tool call ran after a hook failed"）。
- FR-114-09：`PostToolUse`（matcher `REPL`）必須收到 `tool_response`（`code`/`result`/`stdout`/`stderr`/`toolsUsed`/可選 `error`/`uncutOutputNote`），且可回傳 `updatedToolOutput` 遮蔽輸出；block 時未附副本則模型仍讀原文（須文件化並測試）。
- FR-114-10：`UserPromptSubmit` hook 不得收到 code 輸出（v2.1.328+）。
- FR-114-11：OTel：`tool_decision`/`tool_result` 事件須以 `repl_`/`toolu_cc_` 前綴的 `tool_use_id` 標示 code 內呼叫；auto mode 的 classifier 裁決掛在 `REPL` 的 `tool_decision`（含 `request_id`）；tracing（v2.1.333+）下 code 呼叫位於 `claude_code.tool.execution` span 之下。
- FR-114-12：Subagent 僅在其 `tools` 含 `REPL` 時使用 Code Mode；agent teams + in-process 模式下隊友同享 Code Mode（v2.1.326+）。
- FR-114-13：`Ctrl+O` transcript 檢視須以 collapsed `Code` 列顯示每段 code 並可展開；主會話不顯示子代理的 code 列。
- FR-114-14：限制需明示並強制：不支援 Remote Control、Chrome、computer use、Desktop app、cloud sessions、background session、`/fork` 至背景；不支援 gateway／Claude for Government；HIPAA / ZDR 組織不可用；模型限 Opus 5.5/Sonnet 5.5/Haiku 5.5/Fable 5.2；雲端供應商需 v2.1.331+。

# 非功能需求
- NFR-114-01：Code Mode 預設關閉；實驗性質明示於啟用流程與 `/status` 訊息。
- NFR-114-02：遮蔽/稽核路徑不得洩漏 `OTEL_LOG_*` 未明示允許的內容；文件須明列 `OTEL_LOG_TOOL_DETAILS`／`OTEL_LOG_TOOL_CONTENT` 等開關。
- NFR-114-03：停用後重啟不殘留 Code Mode 狀態；`--resume` 行為如 FR-114-04。
- NFR-114-04：拒絕原因（feature flag、版本、provider、org policy、model、mod）須以共用表格呈現於 UI，且 `/status` 可見。

# 驗收條件（可測試）
- AC-114-01：`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1` 啟動 → 首次提示確認 → 頂部顯示 `is on`；專案 settings 設 `1` 而使用者層未設 → 不啟用。
- AC-114-02：`…=0`（任一層）→ 不啟用，即使其他層為 `1`。
- AC-114-03：詢問一個需要跨檔搜尋取代的任務，模型產出單一 `REPL` 呼叫；`Ctrl+O` 可見 `Code` 列且可展開；diff 出現在對話中而非 code。
- AC-114-04：auto mode 下 `deny Bash(git push *)` → code 內的 `git push` 被拒；`Grep` deny 規則 → code 內搜尋被拒。
- AC-114-05：`PreToolUse` matcher `REPL` 的 `ask` 規則 → 整段 code 前出現 REPL 權限提示。
- AC-114-06：等待中 code 執行 10 分鐘 + ε → 被停止；轉背景後 >10 分鐘仍可完成（≤2 小時），`/tasks` 可見且可 `x` 停止。
- AC-114-07：`PostToolUse`(REPL) hook 回傳遮蔽後的 `updatedToolOutput` → 模型只看到遮蔽文字；hook 崩潰 → 模型收到原文但會話不崩潰。
- AC-114-08：auto mode + OTel：`tool_result` 中 code 內 Bash 呼叫帶 `repl_` 前綴 `tool_use_id`；`REPL` 的 `tool_decision` 帶 classifier verdict。
- AC-114-09：附加到 Code Mode 會話後 `claude --continue`（變數未設）→ 拒絕恢復並顯示原因；以 `1` 恢復成功。

# 相依
- REQ-004-hooks（PreToolUse/PostToolUse/onFailure 語義）、REQ-109-interrupt-hook
- REQ-006-subagents、REQ-084-agent-view（subagent／背景工作與 `/tasks`）
- REQ-088-loop-scheduled-tasks、REQ-112-session-tasks（`/tasks` 呈現背景 code）
- REQ-013-model-selection（模型/別名解析）、REQ-022-betas 或對應 feature-flag 機制
- 權限規則與 `permissions.md` 對齊的既有 REQ

# 建議里程碑
M3 — 實驗性、限定帳號/模型/平台；先做文件與旗標對齊，再評估導入。

# 開放問題
- `REPL` 工具的完整輸入/輸出 schema 與錯誤碼未公開；`request_id` 與 `repl_`/`toolu_cc_` 前綴的穩定性需實測。
- auto mode classifier 對 code 的審查標準未公開；誤判回報與申訴管道未明。
- Code Mode 與 MCP、hooks 的組合在宣告式 managed settings 下的優先序需實測。
- 是否支援 `--print`/非互動模式？文件僅述互動式終端機；需以實測確認。
