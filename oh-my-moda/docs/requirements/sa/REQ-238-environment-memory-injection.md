# REQ-238：environment memory injection（環境資訊注入：cwd／platform／date／git status）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
ommd 的 system prompt 必須注入當前工作環境的上下文資訊，包括工作目錄（cwd）、平台資訊（作業系統、架構）、當前日期、git 狀態（分支、未提交變更），使模型能提供具體且相關的協助，而不需使用者每次重複說明環境細節。

## Claude Code 行為（來源）
- system prompt 中嵌入每使用者／每機段落（cwd、環境資訊、memory paths、git status、auto memory 位置）；`--exclude-dynamic-system-prompt-sections` 將這些段落移入第一則 user message，僅於預設 system prompt 適用【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts（2026-12-12 讀取）】。
- CLAUDE.md 內容及 cwd／platform／shell／OS 版本等環境細節「不影響 system prompt 快取，因為 Claude Code 將它們放在對話中，而非 system prompt」【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts "Improve prompt caching across users and machines"（2026-12-12 讀取）】。

## 使用者故事
作為開發者，我希望 ommd 能了解我的當前工作環境（在哪個目錄、什麼平台、今天幾號、git 分支與狀態），提供更具體且相關的協助，而不需要我在每次互動中重複說明環境細節。

## 功能需求 (FR)
FR-238-01（工作目錄）：ommd 的 system prompt 必須包含當前工作目錄的絕對路徑。
FR-238-02（平台資訊）：ommd 的 system prompt 必須包含執行平台資訊（作業系統、架構）。
FR-238-03（當前日期）：ommd 的 system prompt 必須包含當前日期。
FR-238-04（git 狀態）：ommd 的 system prompt 必須包含 git 狀態（當前分支名稱、是否有未提交的變更）。
FR-238-05（可排除動態段落）：若設定 `--exclude-dynamic-system-prompt-sections`，上述動態段落必須從 system prompt 移出並附於第一則 user message（參照 REQ-144/155 旗標規範，此處不重複）。

## 非功能需求 (NFR)
NFR-238-01：注入的環境資訊必須準確反映當前狀態（cwd 必須為當前目錄，git 狀態必須即時）。
NFR-238-02：環境資訊注入不得使啟動時間增加超過 100ms（本機檔案，快取可）。
NFR-238-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-238-01：執行 `ommd --print` 於已知目錄，擷取送出之 system prompt，確認包含正確的當前工作目錄絕對路徑。
AC-238-02：擷取 system prompt 內容，確認包含正確的平台資訊（例如 `Linux`、`x86_64`）。
AC-238-03：擷取 system prompt 內容，確認包含當前的正確日期。
AC-238-04：在不同 git 狀態下（不同分支、有無未提交變更），擷取 system prompt 內容，確認正確反映當前 git 狀態。

## 相依
- REQ-144-exclude-dynamic-system-prompt-sections.md（動態段落排除旗標）
- REQ-155-system-prompt-snapshot.md（system prompt 快照）

## 建議里程碑
M3 — 環境感知功能；可與 REQ-237、REQ-239 同批交付；實際排程由 PM 決定。

## 優先序與規模
- 優先序：P0
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-144[REQ-144 exclude-dynamic-sections] --> REQ-238[REQ-238 environment injection]
    REQ-155[REQ-155 system-prompt-snapshot] --> REQ-238
```

## 開放問題（待裁決）
- OQ-1：環境資訊是否應於每則請求重新擷取，還是僅於會話啟動時擷取一次？
- OQ-2：git 狀態擷取失敗（非 git 目錄）時，是靜默跳過還是發出警告？

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源，定義 cwd／platform／date／git status 注入，補充可測驗收條件與優先序。
