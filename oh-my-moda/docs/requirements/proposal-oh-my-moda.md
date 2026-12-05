# oh my moda 提案書

## 1. 問題陳述與動機

目前 oh-my-moda 專案正在開發 ommd CLI，目標是實作一個對標 Claude Code 的終端介面，透過 moda 模型（OpenAI 相容 /chat/completions）提供 AI 助理功能。然而，現有實作存在多項限制：無法正確編譯、工具呼叫未正確傳遞給模型、缺少互動 REPL、未實作 streaming 及 hooks、UI 未與 CLI 整合。為使 ommd 能在 oh-my-moda 多角色 Herdr 工作流中取代 moda 成為 self-hosting 的核心組件，必須系統規劃功能實現路徑，明確開發優先級與里程碑，確保專案能朝穩定、可用的方向前進。

## 2. 目標與非目標

### 目標
- 實作 ommd CLI 的核心功能，使其能夠取代 moda 在各角色 tab 中的使用。
- 提供互動式 REPL，支援工具呼叫（Read、Edit、Write、Bash、Grep、Glob 等）、權限模式、hooks、skills、subagents、MCP、streaming、context 壓縮及 session 續接。
- 確保 ommd 能透過 OpenAI 相容 API 接入 moda 模型，並正確處理工具定義與呼叫。
- 建立可量測的里程碑，每個里程碑具有明確的驗收標準。

### 非目標
- 不涉及模型訓練或 moda 模型本身的改進。
- 不負責 Herdr 多工終端機的實作或維護。
- 不開發與 ommd 無關的外部服務（例如網頁儀表板）。
- 不處理非核心功能的優化（例如高級 UI 主題），除非為達到里程碑必要。

## 產品原則：對標 Claude Code

（使用者 2026-12-05 裁示；作為所有 REQ 與驗收的判準。）

- ommd 與 Claude Code 行為不一致時，一律以 Claude Code 的行為為目標，包括參數名稱、預設值、輸出格式、斜線命令、設定檔位置。
- 既有 REQ、backlog 或實作與 Claude Code 衝突時，視為待修正的缺口，不視為設計差異。
- 只有 moda 平台本身的需要可以例外，例如模型清單來自 moda 端點。例外必須記錄理由，並經 pm 核准。
- sa 的對照表中，不一致項目一律標 🟡 或 ❌，並註明「依原則以 Claude Code 為準」。

## 3. 目標使用者與使用情境

### 目標使用者
- 參與 oh-my-moda 專案的開發者，包含 Lead、SWE、PM、Test、Platform、QA 及 Coordinator 等角色。
- 需要在終端中進行代碼編輯、除錯、建構、測試及部署等操作的工程師。

### 使用情境
- 在 Herdr 工作流中，各角色 tab 預設執行 `moda` 指令。未來目標是讓 ommd 取代 moda，使每個角色能在各自 tab 中使用 ommd 進行任務。
- 例如：SWE 在撰寫代碼時呼叫 ommd 進行程式編輯或單元測試；Test 撰寫測試腳本時請 ommd 生成測試案例；Platform 設定 CI/CD 時請 ommd 編寫部署腳本。
- ommd 必須支援互動式對話（REPL）、工具鏈操作（如讀取檔案、執行 bash 指令）以及狀態續接（例如跨會話保持對話歷史）。

## 4. 功能對標矩陣

| Claude Code 核心能力 | 優先級 | 對應里程碑 | 說明 |
|----------------------|--------|------------|------|
| 互動 REPL            | Must   | M2         | 支援連續對話、指令歷史及即時回應。 |
| 工具呼叫 (Read/Edit/Write) | Must   | M1         | 能讀取、編輯及寫入檔案，正確處理工具參數（function.arguments 為 JSON 字串）。 |
| 工具呼叫 (Bash/Grep/Glob) | Must   | M1         | 支援執行 shell 指令、搜尋檔案及路徑匹配。 |
| 權限模式             | Should | M2         | 實作允許/拒絕工具呼叫的機制，可透過設定檔調整。 |
| hooks                | Could  | M3         | 支援預設及自訂 hooks（例如 pre-tool、post-tool）。 |
| skills               | Should | M2         | 載入及執行預定義技能（如 code-review、simplify）。 |
| subagents            | Could  | M3         | 支援派遣子代理處理子任務。 |
| MCP (Model Context Protocol) | Could  | M3         | 與外部服務或資料源交互的標準化介面。 |
| streaming            | Should | M2         | 實作逐詞回應（token-by-token）以減少延遲感。 |
| context 壓縮         | Should | M2         | 在對話歷史過長時自動摘要以節省 token。 |
| session 續接         | Could  | M3         | 支援跨會話保持對話歷史及狀態。 |
| 設定檔               | Must   | M0         | 讀取 ~/.claude/settings.json 等設定，允許自訂行為。 |

## 5. 里程碑

### M0: 可編譯與基本設定
- **目標**：修正編譯錯誤，使 `cargo build --workspace` 成功。
- **驗收標準**：
  - 工作空間中的所有 crate 能透過 `cargo build --workspace` 編譯無誤。
  - ommd 能啟動並讀取設定檔（例如 ~/.claude/settings.json）。

### M1: 工具呼叫可用
- **目標**：實作基本工具呼讀（Read、Edit、Write、Bash、Grep、Glob），並正確傳遞工具參數給模型。
- **驗收標準**：
  - 在互動模式下，使用者能透過自然語言指令 ommd 執行檔案讀取（例如「讀取 README.md」）。
  - 工具呼叫的參數正確封裝為 JSON 字串傳遞給模型的 `function.arguments` 欄位。
  - 模型返回的工具呼叫結果能被 ommd 正確解析並執行後續動作。

### M2: 互動 REPL 與 self-hosting 基礎
- **目標**：實作互動式 REPL，支援連續對話、工具鏈操作、權限模式及 streaming，使 ommd 能取代 moda 進行基本任務。
- **驗收標準**：
  - ommd 能進入 REPL 模式，支援指令歷史（上下鍵）及即時回應。
  - 支援工具鏈操作（例如先讀取檔案再編輯）。
  - 權限模式可透過設定檔啟用，於首次工具呼叫時詢問使用者允許與否。
  - streaming 實作：模型回應以逐詞方式顯示。
  - 在 Herdr 的 swe-1 tab 中，將 `moda` 換成 `ommd` 後，能完成基本的程式編輯任務（如新增函式）。

### M3: 擴充功能與穩定性
- **目標**：加入 hooks、skills、subagents、MCP 及 context 壓縮，提升穩定性與擴充性。
- **驗收標準**：
  - 能載入並執行內建 skills（例如 code-review）。
  - 支援自訂 hooks（例如在工具執行前後記錄日誌）。
  - 能派遣子代理處理簡單子任務（例如搜尋專案中所有 TODO 注釋）。
  - context 壓縮在對話超過設定閾值時自動觸發，不影響對話連貫性。
  - 在多角色 Herdr 工作流中，所有角色 tab 使用 ommd 後，能完成各自的日常任務而不崩潰。

## 6. 風險與相依

- **模型能力風險**：muda 模型對工具呼叫的支援程度可能影響實作複雜度。若模型無法可靠解析工具呼叫，可能需要在客戶端加強解析或容錯機制。
- **API 相容性**： moda 模型必須遵守 OpenAI 相容的 /chat/completions 格式，特別是工具呼叫的 `function.arguments` 欄位。若有偏差，需進行適配。
- **開發資源**：專案目前依賴少數貢獻者，功能實現進度可能受人力限制。需透過里程碑分階段交付，確保每個階段有可見成果。
- **相依 Herdr**： ommd 在 Herdr 中的表現終端相依於 Herdr 的實作，若 Herdr 有變動可能需要調整。

## 7. 待 lead 決策的開放問題清單

1. 是否優先實作所有工具呼叫（Read/Edit/Write/Bash/Grep/Glob）還是先專注於核心子集（如 Read/Edit/Write）以加速 M1？
2. 權限模式的預設狀態應為啟用还是關閉？若預設關閉，何時切換為啟用？
3. 是否在 M2 實作完整的 hooks 機制，或僅預留介面讓後續實作？
4. context 壓縮的摘要演算法採用何種簡單實作（例如取前後段落）还是使用更複雜的模型摘要？
5. 是否讓 ommd 在 M2 就支援 basic subagents（如單一工具呼叫的子代理），或等到 M3 再實作完整功能？

---
**附註**：本提案文件僅敘述需求與規劃，技術實作細節將由 Lead 及 SWE 在設計階段決定。