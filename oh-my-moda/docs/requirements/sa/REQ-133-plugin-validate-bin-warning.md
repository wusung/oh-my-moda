# 功能說明
Claude Code 2.1.336 起，`claude plugin validate` 會對含有 `bin/` 目錄且內含檔案的外掛發出 warning，因為 claude.ai 拒絕這類外掛；搭配 `--strict` 時，此 warning 會使驗證失敗。本 REQ 規範 ommd `plugin validate` 的對應行為。

# Claude Code 行為（來源）
Claude Code 2.1.336（2026-12-03）changelog，Added 節，逐字原文：

> Added a
> `claude plugin validate`
> warning for a plugin with files in its
> `bin/`
> folder, which claude.ai refuses;
> `--strict`
> now fails on such a plugin

【來源: https://code.claude.com/docs/en/changelog（2.1.336, 2026-12-03）】

補充脈絡（不改寫來源語意）：
- 來源只說明兩點：(1) `bin/` 目錄內有檔案的外掛會收到 warning；(2) `--strict` 會使該 warning 造成失敗。
- 來源未說明 `bin/` 檔案被 claude.ai 拒絕的原因、warning 的輸出格式、是否僅檢查外掛根目錄的 `bin/`、marketplace 來源是否同樣適用、空 `bin/` 目錄是否算（不算——「with files in its `bin/` folder」限定有檔案）；這些列為開放問題，不自行發明。
- 本 REQ 不涵蓋 TypeScript hooks 型別檢查（見 REQ-132）與 `engines["claude-code"]` 閘控（見 REQ-131）。

# 使用者故事
作為準備發佈外掛的作者，我希望 `ommd plugin validate` 能提前警告我的外掛帶有 claude.ai 會拒絕的 `bin/` 產物，讓我在提交 marketplace 前就修正，而不是等上架或安裝時才被拒。

# 功能需求 (FR)
- FR-133-01：`ommd plugin validate <path>` 發現外掛根目錄 `bin/` 內有檔案時，必須輸出一項 warning，指出該 `bin/` 內容與 claude.ai 拒絕的事實。
- FR-133-02：未傳 `--strict` 時，此 warning 不影響 validate 退出碼（成敗仍由既有 validate 規則決定）。
- FR-133-03：傳入 `--strict` 時，此 warning 必須使 validate 以非零退出碼結束。
- FR-133-04：`bin/` 目錄不存在、或 `bin/` 存在但為空時，不得產生此 warning。
- FR-133-05：此檢查僅為靜態存在性檢查，不得執行 `bin/` 內的任何檔案。

# 非功能需求
- NFR-133-01：檢查為純本地檔案系統操作，不得引入網路請求。
- NFR-133-02：warning 訊息必須包含外掛名稱與 `bin/` 路徑，格式與既有 validate 的 warning 格式一致。

# 驗收條件（可測試）
- AC-133-01：fixture 外掛含 `bin/tool`（任意檔案）→ 執行 `validate` 輸出含 bin/ 相關 warning；無 `--strict` 時退出碼為 0（假設既有規則全過）。
- AC-133-02：同一 fixture 加 `--strict` → 退出碼非零，輸出指明該 warning。
- AC-133-03：fixture 外掛無 `bin/` 目錄 → 無此 warning，行為同現行。
- AC-133-04：fixture 外掛 `bin/` 為空目錄 → 無此 warning。
- AC-133-05：validation 期間 `bin/` 內檔案未被執行（以副作用腳本驗證無副作用檔案產生）。

# 開放問題（待確認，不自行決定）
- 判定範圍：只看外掛根目錄的 `bin/`，還是遞迴子目錄／巢狀外掛（marketplace 內多個 plugin）？
- `bin/` 內檔案的判定（僅一般檔案？符號連結？隱藏檔？）。
- 此 warning 是否也適用於 marketplace 清單驗證（`plugin validate <marketplace>`），還是僅單一外掛目錄？
- warning 文案與代碼（machine-readable code）為何；是否進入 JSON 輸出（若 validate 支援）。
- 與 `--strict` 的互動：是否與 REQ-132 的型別檢查 finding 一同提升退出碼（共用同一 `--strict` 語意），或各自獨立？
- 修正指引：訊息中應建議的處置（移除 bin/、改放 hooks/ 等）為何——需以上游文件為準。

# 相依
- REQ-063-plugin-command.md（`plugin validate` 主體，FR-063-06／AC-063-03 的延伸）
- REQ-132-plugin-validate-ts-hooks.md（同為 validate 嚴格化；`--strict` 語意應一致）
- REQ-131-plugin-engines-version-gate.md（同一 plugin validate 面，依序執行順序可於 open question 對齊）
- REQ-044-plugin-dir.md、REQ-045-plugin-url.md（被驗證外掛的載入路徑）

# 建議里程碑
M2 — 隨 plugin 管理面（REQ-063／REQ-131／REQ-132）同批實作。
