> **2026-12-31（sa，SA-218）查證結果：Claude Code 沒有 `forward-subagent` 子命令，本 REQ 下方「Claude Code 行為」與 FR／AC 不成立，不得據以實作。** 依 PM 的解除條件：否決，併入 D-370 移除。
> - CC 2.1.356、2.1.357、2.1.358 的 `claude --help` 的 `Commands:` 都沒有它；2.1.358 執行 `claude forward-subagent --subagent-type x --prompt y` 回 `error: unknown option '--subagent-type'`（結束碼 1）；`claude forward-subagent --help` 只印頂層說明（與不存在的字串 `zzz-nosuch` 相同）。
> - 官方 cli-reference 只有旗標 `--forward-subagent-text`（輸出子代理文字），與本 REQ 無關。原文引用的「`ommd --help forward-subagent`」不是 CC 來源。
> - 輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-218/out/`。

# 功能說明
ommd 必須提供 forward-subagent 子命令，允許使用者向特定類型的 subagent 發送提示詞並取得回應，而不需要在當前會話中啟動新的 subagent。此功能使得 oh-my-moda 能夠支援更直接的代理間通訊模式，類似於 Claude Code 的 forward-subagent 功能。

# Claude Code 行為（含來源）
Claude Code 提供了 forward-subagent 子命令，允許使用者向特定的 subagent 類型發送提示詞：
- `forward-subagent --subagent-type <subagent-type> --prompt <prompt>`：向指定類型的 subagent 發送提示詞並取得回應【來源: ommd --help forward-subagent】
- 支援透過 `--subagent-type` 指定目標 subagent 類型
- 支援可選的 `--task-id`、`--metadata`、`--project` 參數
- 回應會在當前會話中顯示，但不會修改主會話的對話歷史
- 需要目標 subagent 類型先前已透過 `--agents` 或 `--agents-file` 參數載入或創建

# 使用者故事
作為 oh-my-moda 項目的開發者，我希望能夠向特定 subagent 類型發送提示詞以取得專門的回應，而不影響主會話的狀態。這樣我就能在需要專業知識時諮詢特定領域的 subagent，例如讓程式審查 subagent 檢查程式碼或讓安全 subagent 檢查潛在威脅。

# 功能需求 (FR)
- **FR-218-01**：ommd 必須提供 `forward-subagent` 子命令，接受 `--subagent-type` 和 `--prompt` 作為必要參數
- **FR-218-02**：執行 `forward-subagent` 時，必須向指定 subagent 類型發送提示詞並取得其回應
- **FR-218-03**：`forward-subagent` 必須支援透過 `--subagent-type` 指定目標 subagent 類型
- **FR-218-04**：`forward-subagent` 的回應必須在當前會話中顯示，但不會被加入主會話的對話歷史中
- **FR-218-05**：如果指定的 subagent 類型不存在或未載入，`forward-subagent` 必須返回明確的錯誤訊息
- **FR-218-06**：`forward-subagent` 必須支援可選的 `--task-id`、`--metadata`、`--project` 參數
- **FR-218-07**：`forward-subagent` 必須尊重目標 subagent 類型的工具可用性設定和權限規則

# 非功能需求 (NFR)
- **NFR-218-01**：`forward-subagent` 命令的執行延遲不得超過 500ms（不包括模型推理時間）
- **NFR-218-02**：該功能必須與現有的 subagent 和 agent teams 功能相容
- **NFR-218-03**：不得因使用 `forward-subagent` 而洩漏任何 subagent 的內部狀態或會話資料

# 驗收條件（可測試）
- **AC-218-01**：執行 `ommd forward-subagent --subagent-type reviewer --prompt "檢查這段程式碼是否有漏洞"` 時（假設 reviewer subagent 類型已載入），系統必須顯示該 subagent 類型的回應
- **AC-218-02**：執行 `ommd forward-subagent --subagent-type nonexistent --prompt "test"` 時，系統必須返回錯誤訊息表明指定的 subagent 類型不存在
- **AC-218-03**：`forward-subagent` 的回應不得被加入 `ommd memory` 或主會話的對話歷史中
- **AC-218-04**：`forward-subagent` 必須支援透過 `--subagent-type` 指定目標 subagent 類型
- **AC-218-05**：`cargo test --workspace` 必須全綠

# 相依
- REQ-006-subagents（subagent 機制）
- REQ-014-custom-agents（自定義代理載入）
- REQ-035-agent（--agent 和 --agents 參數）
- REQ-213-agents-file（--agents-file 參數）

# 開放問題
- OQ-1：forward-subagent 的回應應該如何格式化？是應該保持原始回應格式，還是應該添加一些標識來區分它來自特定 subagent 類型？
- OQ-2：是否應該允許 forward-subagent 存取和修改目標 subagent 的內部狀態？
- OQ-3：forward-subagent 應該有什麼樣的權限檢查機制？

# 建議里程碑
M2 — 核心代理通訊功能；可與 REQ-006、REQ-014、REQ-035、REQ-213 同批交付；實際排程由 PM 決定。

# 變更紀錄
- 2026-12-07：初始版本，根據研究 Claude Code forward-subagent 功能並識別 oh-my-moda 缺失的對應 REQ 檔案而撰寫。