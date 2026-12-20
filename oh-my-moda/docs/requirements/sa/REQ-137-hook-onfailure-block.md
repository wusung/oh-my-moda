> **已併入 REQ-145（2026-12-20）**：本功能的需求正本改為 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-145-hook-onfailure-block.md`，那份已依 CC 2.1.353 重核並附黑箱實測。本檔保留歷史，不再更新。backlog SA-146 與 SA-311 重複，處置見 REQ-145 OQ-2（PM 裁決）。

# 功能說明
Claude Code 推出 hook 失敗語義 `onFailure: "block"`：當 hook 無法啟動、逾時、或無法正常完成時，被攔截的動作會被阻擋，而不是繼續放行。本 REQ 規範 ommd hooks 系統（不限於 Code Mode）對 `onFailure: "block"` 的對應行為，涵蓋三種來源各自明示的 hook 類型：command/HTTP hooks、Agent SDK hook callbacks、mcp_tool hooks。

# Claude Code 行為（來源）
三個獨立 changelog 條目，逐字原文如下。

2.1.295（2026-10-08），Added 節：

> Added
> `onFailure: "block"`
> for command and HTTP hooks: a hook that can't start, times out, or exits with an unexpected code blocks the action instead of letting it through

2.1.317（2026-11-03），Added 節：

> Added
> `onFailure: "block"`
> for Agent SDK hook callbacks, so a callback that fails blocks the action instead of letting it run

2.1.328（2026-11-19），Added 節：

> Added
> `"onFailure": "block"`
> for `mcp_tool`
> hooks, as for command and HTTP hooks: a hook whose call fails blocks the action

【來源: https://code.claude.com/docs/en/changelog（2.1.295, 2026-10-08；2.1.317, 2026-11-03；2.1.328, 2026-11-19）】

補充脈絡（不改寫來源語意）：
- 來源明示：command hooks 與 HTTP hooks 支援 `onFailure: "block"`——hook 無法啟動、逾時、或以預期外退出碼結束時，阻擋動作而非放行（2.1.295）。
- 來源明示：Agent SDK hook callbacks 支援 `onFailure: "block"`——callback 失敗時阻擋動作，而不是讓它繼續執行（2.1.317）。
- 來源明示：`mcp_tool` hooks 支援 `onFailure: "block"`，語義與 command/HTTP hooks 相同——hook 的呼叫失敗時阻擋動作（2.1.328）。
- 來源**未**說明：未設定 `onFailure` 時各 hook 類型的預設失敗語義；`onFailure` 是否有其他值（如 `continue`）及其語義；「unexpected code」的精確定義；逾時的判定方式；`mcp_tool` 的 "call fails" 涵蓋哪些情況（連線失敗／逾時／工具回傳 error／工具不存在）；`block` 適用的 hook 事件範圍（僅 PreToolUse？其他事件？）；與權限系統的先後順序。這些列為開放問題，不自行發明。
- 本 REQ 不重複 REQ-114（Code Mode hook 失敗語義，v2.1.329+）的內容；REQ-114 涵蓋 Code Mode 脈絡下 command/http hooks 的失敗語義表，本 REQ 涵蓋一般 hooks 面向與 mcp_tool / Agent SDK callback 兩種新 hook 類型的 `onFailure` 支援。兩者是否統一為同一套語義，列為開放問題。
- PARITY-claude-code.md 將「hooks 逾時／blocking 判定」列為 REQ-004 之下不存在的項目；本 REQ 為該缺口提供具體對應。

# 使用者故事
作為為團隊設定 hook 的開發者，我希望當 hook 本身壞掉（無法啟動、逾時、崩潰）時，系統預設可以選擇「寧可阻擋、不要放行」，而不是讓一個失效的安全/檢查 hook 靜默失效而讓動作照常往下走；同時這個語義要一致地套用到 command hook、HTTP hook、Agent SDK callback 與 mcp_tool hook。

# 功能需求 (FR)
- FR-137-01：command hooks 必須支援 `onFailure: "block"`：當 hook 無法啟動、逾時、或以預期外退出碼結束時，被攔截的動作必須被阻擋，不得繼續執行。
- FR-137-02：HTTP hooks 必須支援 `onFailure: "block"`，失敗判定與阻擋語義與 command hooks 一致。
- FR-137-03：Agent SDK hook callbacks 必須支援 `onFailure: "block"`：callback 失敗時，被攔截的動作必須被阻擋，不得讓動作繼續執行。
- FR-137-04：`mcp_tool` hooks 必須支援 `onFailure: "block"`，語義與 command/HTTP hooks 一致：hook 的呼叫失敗時，被攔截的動作必須被阻擋。
- FR-137-05：`onFailure` 為每個 hook 的 opt-in 設定；未設定時，ommd 不得改變既有 hook 失敗行為（向後相容）。
- FR-137-06：`block` 造成的阻擋必須明確歸因：輸出須指出是哪個 hook（名稱/識別）、屬於哪種失敗（無法啟動／逾時／退出碼／callback 例外／mcp 呼叫失敗）。

# 非功能需求
- NFR-137-01：未設定 `onFailure` 的 hook，其失敗行為與現行 ommd 完全一致；不得因本功能改變預設路徑。
- NFR-137-02：阻擋事件必須產生可診斷的紀錄（hook 身分、失敗類型、被阻擋的動作），不得靜默阻擋。
- NFR-137-03：`onFailure: "block"` 的判定不得引入額外的網路請求或改變 hook 的執行方式；僅改變「失敗之後」的處置。

# 驗收條件（可測試）
- AC-137-01：fixture：PreToolUse command hook 設定 `onFailure: "block"`，hook 腳本以非預期退出碼結束 → 工具呼叫被阻擋且未執行。
- AC-137-02：fixture：command hook 指向不存在的路徑（無法啟動）且設定 `onFailure: "block"` → 工具呼叫被阻擋。
- AC-137-03：fixture：command hook 執行超過其逾時上限且設定 `onFailure: "block"` → 工具呼叫被阻擋。
- AC-137-04：fixture：HTTP hook 目標不可達（連線失敗）且設定 `onFailure: "block"` → 工具呼叫被阻擋。
- AC-137-05：fixture：Agent SDK hook callback 拋出例外且設定 `onFailure: "block"` → 對應動作被阻擋，未執行。
- AC-137-06：fixture：mcp_tool hook 呼叫失敗（fixture MCP server 回傳 error 或斷線）且設定 `onFailure: "block"` → 對應動作被阻擋。
- AC-137-07：fixture：相同場景但未設定 `onFailure` → 行為與現行 ommd 一致（不因本功能改變）。
- AC-137-08：阻擋時的輸出／紀錄包含 hook 身分與失敗類型（人類可讀）。

# 開放問題（待確認，不自行決定）
- 未設定 `onFailure` 時各 hook 類型的預設失敗語義為何（command／HTTP／Agent SDK callback／mcp_tool 是否各異）？ommd 暫行採 FR-137-05「維持既有行為」，待裁決。
- `onFailure` 除 `"block"` 外是否支援其他值（例如 `"continue"`）？REQ-114 記錄 Code Mode 語義表中有 `continue`（一律放行），但一般 hooks 面向的來源未明示；是否與 Code Mode 共用同一語義表，待裁決。
- 「unexpected code」的定義：哪些退出碼視為預期（如 0、2）？其餘皆視為 unexpected？
- 逾時如何判定：預設逾時值、可設定上限、逾時是否可標記為可重試。
- `mcp_tool` 的 "call fails" 具體涵蓋哪些情況：連線失敗、逾時、工具不存在、工具回傳 error？各自是否皆觸發 block？
- Agent SDK callback 的 "fails" 具體涵蓋哪些情況：拋例外、回傳 error 結果、或逾時？
- `onFailure: "block"` 適用的 hook 事件範圍：僅 PreToolUse？PostToolUse、UserPromptSubmit 等事件上是否生效、生效時語義為何？
- onFailure 發生在權限檢查之前還是之後；被 block 的動作是否計入權限決策紀錄？
- 與 REQ-114（Code Mode 語義表：未設→逾時拒絕、其他失敗放行至權限檢查；block→一律拒絕；continue→一律放行）的關係：統一語義表、或 Code Mode 維持獨立語義？REQ-114 的「未設→逾時拒絕」與本 REQ 的 FR-137-05「未設→維持既有行為」在一般 hooks 面向是否一致，取決於既有 ommd 行為為何——需 lead 裁決並統一。
- mcp_tool hooks 與 MCP 伺服器設定（mcpServers、REQ-005／REQ-052／REQ-066）的關係：mcp_tool hook 是否可引用任意已設定的 MCP server 工具，或僅限特定範圍？

# 相依
- REQ-004-hooks.md（hooks 系統主體；本 REQ 為其失敗語義的具體擴充）
- REQ-114-code-mode.md（Code Mode hook 失敗語義；需裁決兩處語義是否統一）
- REQ-109-interrupt-hook.md、REQ-118-managed-hooks-load-failure-warning.md、REQ-119-prompt-hook-model-alias.md、REQ-129-hook-progress-heartbeat.md（hooks 家族，行為一致性對照）
- REQ-005-mcp.md、REQ-052-strict-mcp-config.md、REQ-066-mcp-subcommand.md（mcp_tool hook 所依賴的 MCP 設定面）
- PARITY-claude-code.md（「hooks 逾時／blocking 判定」缺口由本 REQ 對應）

# 建議里程碑
M2 — 隨 hooks 系統與 MCP 面同批實作；實際排程由 PM 依 backlog 決定。
