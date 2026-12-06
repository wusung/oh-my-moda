# 功能描述
Hook `onFailure: "block"` 選項可在 command/hooks、HTTP hooks、Agent SDK callbacks、mcp_tool hooks 中設定，當 hook 無法啟動、逾時或以預期外退出碼結束時，使用 `onFailure: "block"` 阻擋相關動作。

# Claude Code 行為（來源）
Claude Code 2.1.295／2.1.317／2.1.328 changelog：
> command 與 HTTP hooks 在 hook 無法啟動、逾時或以預期外退出碼結束時，`onFailure: "block"` 阻擋動作；Agent SDK hook callbacks 支援同一語義；`mcp_tool` hooks 支援同一語義。

# 使用者故事
作為開發者，我希望在設定 hooks 时能够指定失败时的行为，特别是当 hook 无法启动、超时或以意外退出码结束时，能够阻断相关动作以防止系统进入不一致状态。

# 功能需求 (FR)
- FR-145-01：ommd 必须解析 hooks 配置中的 `onFailure: "block"` 选项。
- FR-145-02：当 command hooks 配置了 `onFailure: "block"` 且 hook 无法启动、超时或以预期外退出码结束时，ommd 必须阻断相关的 command 执行。
- FR-145-03：当 HTTP hooks 配置了 `onFailure: "block"` 且 hook 无法启动、超时或以预期外退出码结束时，ommd 必须阻断相关的 HTTP 请求处理。
- FR-145-04：当 Agent SDK callbacks 配置了 `onFailure: "block"` 且 callback 执行失败时，ommd 必须阻断相关的 Agent 操作。
- FR-145-05：当 mcp_tool hooks 配置了 `onFailure: "block"` 且 hook 执行失败时，ommd 必须阻断相关的 MCP 工具操作。

# 非功能需求
- NFR-145-01：此功能不应影响正常执行的 hooks（即那些成功启动、在预期时间内完成并返回预期退出码的 hooks）。
- NFR-145-02：阻断动作应清晰可观测，使用户能够了解为什么某个操作被阻断。
- NFR-145-03：该功能应与其他 hook 配置选项（如 `onSuccess`、`timeout` 等）兼容。

# 驗收條件（可測試）
- AC-145-01：配置了 `onFailure: "block"` 的 command hook 在hook脚本故意退出非零碼時，ommd應該阻擋command的執行並顯示適當錯誤訊息。
- AC-145-02：配置了 `onFailure: "block"` 的 HTTP hook 在hook服務無法連線時，ommd應該阻擋相關HTTP請求的處理。
- AC-145-03：配置了 `onFailure: "block"` 的 Agent SDK callback 在callback拋出未捕獲異常時，ommd應該阻擋相關的Agent操作。
- AC-145-04：配置了 `onFailure: "block"` 的 mcp_tool hook 在hook執行失敗時，ommd應該阻擋相關的MCP工具操作。
- AC-145-05：未配置 `onFailure: "block"` 或配置為其他值的 hooks 在失敗時應該按照預設行為繼續執行（不應被此功能影響）。

# 開放問題（待確認，不自行決定）
- 阻斷動作的具體行為是什麼（是拋出特定錯誤、返回特定退出碼，還是其他方式）？
- 是否應該提供自訂錯誤訊息的機制？
- 此選項是否應該適用於所有類型的 hooks，還是只適用於特定類型？
- 是否應該有全局預設值，當未在具體hook中指定時使用？

# 依賴
- REQ-004-hooks.md（hooks基礎功能）
- REQ-065-mcp.md（MCP工具支持，若適用則需要）

# 建議里程碑
M2 — 範圍聚焦於單一hook選項的解析與行為，依賴現有hooks系統；實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據Claude Code changelog撰寫。