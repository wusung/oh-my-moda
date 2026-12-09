# 功能說明
ommd 的 system prompt 必須包含環境資訊注入功能，以提供當前工作環境的上下文資訊，包括工作目錄、平台資訊、日期、git 狀態以及記憶體和 CLAUDE.md 內容。

# Claude Code 行為（來源）
基於官方文件及實際觀察（2026-12-09 整理）：
- 環境資訊注入：包括當前工作目錄、平台資訊、當前日期、git 狀態（分支、未提交的變更）
- memory／CLAUDE.md 注入：如果專案根目錄存在 `CLAUDE.md` 或 `.claude.md`，其內容應被納入 system prompt
- 輸出風格切換：可透過 `/output-style` 或設定切換簡潔／詳細模式

# 使用者故事
作為開發者，我希望 ommd 能了解我的當前工作環境，提供更具體和相關的協助，而不需要我在每次互動中重複說明環境細節。

# 功能需求 (FR)
- **FR-238-01（環境資訊注入-工作目錄）**： ommd 的 system prompt 必須包含當前工作目錄的絕對路徑資訊
- **FR-238-02（環境資訊注入-平台資訊）**： ommd 的 system prompt 必須包含執行平台的資訊（作業系統、架構等）
- **FR-238-03（環境資訊注入-當前日期）**： ommd 的 system prompt 必須包含當前日期資訊
- **FR-238-04（環境資訊注入-git 狀態）**： ommd 的 system prompt 必須包含 git 狀態資訊，包括當前分支名稱以及是否有未提交的變更
- **FR-238-05（memory／CLAUDE.md 注入）**： 如果專案根目錄存在 `CLAUDE.md` 或 `.claude.md` 檔案，ommd 必須將該檔案的內容納入其 system prompt
- **FR-238-06（輸出風格切換）**： ommd 必須提供 mechanism 讓使用者可以在簡潔模式和詳細模式間切換，例如透過 `/output-style` 斜線指令或相關設定選項

# 非功能需求
- **NFR-238-01（資訊準確性）**： 注入的環境資訊必須準確反映當前狀態
- **NFR-238-02（現有測試相容）**： 既有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能

# 驗收條件（可測試）
- **AC-238-01（環境資訊注入-工作目錄）**： 透過 `/context` 或相關檢查機制，可以驗證 ommd 的 system prompt 包含正確的當前工作目錄路徑
- **AC-238-02（環境資訊注入-平台資訊）**： 透過檢查 system prompt 內容，可以驗證包含正確的平台資訊（例如 Linux、x86_64 等）
- **AC-238-03（環境資訊注入-當前日期）**： 透過檢查 system prompt 內容，可以驗證包含當前的正確日期
- **AC-238-04（環境資訊注入-git 狀態）**： 在不同的 git 狀態下（不同分支、有無未提交變更），透過檢查 system prompt 內容，可以驗證正確反映當前 git 狀態
- **AC-238-05（memory／CLAUDE.md 注入）**： 當專案目錄存在 CLAUDE.md 檔案時，透過檢查 system prompt 內容，可以驗證該檔案內容已被納入；當檔案被修改或移除時，system prompt 應相應變化
- **AC-238-06（輸出風格切換）**： 使用 `/output-style concise` 和 `/output-style detailed` 指令時，ommd 的回應長度和詳細程度必須有明顯差異；透過相關設定選項切換時亦應有相應效果

# 開放問題（不自行裁決）
- 無

# 相依
- REQ-008-memory.md（memory：記憶體功能）

# 建議里程碑
M3 — 環境感知功能；可與 REQ-237、REQ-239 同批交付；實際排程由 PM 決定。

# 變更紀錄
- 2026-12-09：初始版本，根據 Claude Code system prompt 研究撰寫。
