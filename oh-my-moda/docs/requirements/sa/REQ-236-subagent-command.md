# 功能描述
`subagent` 子命令提供背景代理的管理功能，允許使用者列出、查詢、創建和終止背景代理（subagents）。

# Claude Code 行為（來源）
基於 `ommd --help` 顯示，`subagent` 子命令用於管理背景代理。

# 使用者故事
作為開發者，我希望能夠透過 `subagent` 子命令來管理背景代理的生命週期，這樣我就可以監控和控制背景中執行的任務，而不需要透過程式化介面或直接操作內部狀態。

# 功能需求 (FR)
FR-236-01: 系統必須實作 `subagent` 子命令作為 ommd 的頂層命令。
FR-236-02: `subagent list` 必須列出所有目前 active 的背景代理，顯示它们的 UUID、狀態和創建時間。
FR-236-03: `subagent get <uuid>` 必須顯示指定 UUID 的背景代理詳細資訊，包括狀態、創建時間、最後活動時間和分配的工具。
FR-236-04: `subagent create --type <agent-type> [--prompt <prompt>]` 必須創建一個新的背景代理，使用指定的代理類型和可選的初始提示詞。
FR-236-05: `subagent terminate <uuid>` 必須終止指定 UUID 的背景代理；在背景代理已經終止時執行應該是冪等操作。
FR-236-06: `subagent` 子命令必須支援適當的錯誤處理，例如當指定的 UUID 不存在時返回明確的錯誤訊息。

# 非功能需求 (NFR)
NFR-236-01: `subagent list` 和 `subagent get` 操作不得發出網路請求，僅讀取本地狀態。
NFR-236-02: 背景代理的 UUID 必須是唯一的且不可預測（建議使用 UUID v4）。
NFR-236-03: 終止背景代理應該適當清理其資源，包括任何分配的工作目錄或暫存檔案。
NFR-236-04: 所有子命令必須提供清晰的使用說明和錯誤訊息。

# 驗收條件（可測試）
AC-236-01: 執行 `ommd subagent --help` 應該顯示可用的子命令及其說明。
AC-236-02: 執行 `ommd subagent list` 在沒有 active 背景代理時應該返回空列表或適當訊息。
AC-236-03: 執行 `ommd subagent create --type general-purpose` 應該成功創建一個背景代理並返回其 UUID。
AC-236-04: 執行 `ommd subagent get <uuid>` 應該返回剛才創建的背景代理的詳細資訊。
AC-236-05: 執行 `ommd subagent terminate <uuid>` 應該成功終止背景代理；後續對該 UUID 的操作應該返回適當的錯誤訊息。
AC-236-06: 執行 `ommd subagent terminate <non-existent-uuid>` 應該返回明確的錯誤訊息但不應該導致程式崩潰。

# 相依
- REQ-006-subagents（背景代理核心功能）
- REQ-011-config-layers（設定檔層級機制，用於代理類型配置）
- REQ-021-project（專案名稱設定，可能用於代理命名）

# 建議里程碑
M2 — 屬於核心 CLI 功能的擴充，建議在基本記憶體和會話管理功能完成後實作。

# 開放問題
- OQ-1: `subagent create` 應該接受什麼樣的參數來配置背景代理？（例如，是否應該支援指定工作目錄、環境變數或工具白名單）
- OQ-2: 應該如何處理背景代理的標準輸出和錯誤輸出？是應該捕獲並緩存，還是允許它們直接輸出？
- OQ-3: 是否應該提供 `subagent resume` 或類似的功能來重新連接到已終止的背景代理？