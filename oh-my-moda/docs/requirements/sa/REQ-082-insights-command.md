# 功能說明
`/insights` 產生一份關於「使用者如何使用 Claude Code」的本機分析報告（HTML），內容涵蓋工作內容、摩擦點（如誤解的請求、有 bug 的程式碼）、提升使用效率的建議；分析最近且未分析過的會話，報告寫入 `~/.claude/usage-data/report.html` 並保留帶時間戳的副本。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/costs 中 "Analyze your usage patterns" 節（2026-12 擷取）：
- 單次執行最多分析 200 個先前未分析過的會話，跳過過短的會話；報告標頭顯示分析數量/總數（如 `200 sessions (412 total)`）。{: .doc}
- 報告寫入 `~/.claude/usage-data/report.html`，每次執行另存帶時間戳副本；依 `cleanupPeriodDays`（預設 30 天）排程於啟動時清理。{: .doc}
- 若 session 啟用 auto mode 且近期會話大多非 auto mode 執行，報告可附「auto mode 原可處理多少權限提示」的估算。{: .doc}
- 分析以與一般會話相同的 provider/帳號執行，所用 token 計入方案/API 用量；其他裝置與 claude.ai 的會話不納入。{: .doc}
- 任何方案、任何 provider 皆可使用。{: .doc}

# 使用者故事
作為每日大量使用 AI 編碼代理的開發者，我希望定期取得一份關於自己使用模式的客觀報告（哪裡卡住、哪裡浪費、如何改善），而不必自己翻會話記錄。

# 功能需求 (FR)
- FR-082-01：系統必須實作 `/insights`：掃描本機會話歷史（僅本機），挑選最多 200 個過往未分析的會話進行分析，過短會話自動略過。
- FR-082-02：報告必須輸出為獨立 HTML 檔至 `~/.claude/usage-data/report.html`，並保留帶時間戳的歷次副本。
- FR-082-03：報告內容必須涵蓋：工作主題分佈、摩擦點（如誤解的請求、產生 bug 的程式碼）、可行的使用建議；標頭須顯示 `analyzed (total)` 數字。
- FR-082-04：若適用（auto mode 可用且近期未使用），報告必須附 auto mode 可節省的權限提示估算。
- FR-082-05：報告生成以與一般會話相同的 provider/模型執行；token 計入同一帳戶用量；不上傳除分析請求外的任何資料。
- FR-082-06：逾期檔案（超過 `cleanupPeriodDays`，預設 30 天）於啟動時清理。

# 非功能需求 (NFR)
- NFR-082-01：分析僅使用本機會話資料；不得讀取或上傳其他專案的本機檔案內容以外的資料（會話記錄本身除外）。
- NFR-082-02：報告 HTML 必須為自包含檔案（無外部資源請求），可離線開啟。
- NFR-082-03：分析失敗（如模型錯誤）必須明確報錯且不刪除既有報告。

# 驗收條件（可測試）
- AC-082-01：執行 `/insights` 後 `~/.claude/usage-data/report.html` 存在且可離線開啟，內含 analyzed/total 標頭。
- AC-082-02：連續執行兩次，目錄內出現兩份帶時間戳副本，最新檔內容被覆寫。
- AC-082-03：30+ 天前的報告檔於下次啟動時被清理（以 fake mtime 驗證）。
- AC-082-04：會話數多於 200 時，標頭顯示 `200 sessions (N total)` 且 N>200。
- AC-082-05：`/insights` 的 token 用量計入該會話的 /usage 統計。

# 相依
- REQ-010-session-resume（會話歷史來源）。
- REQ-011-config-layers（`cleanupPeriodDays` 設定）。
- REQ-081-usage-command（用量統計呈現；可交叉連結）。
- REQ-002-permission-mode（auto mode 估算的前提）。

# 建議里程碑
M3 — 屬於個人效能洞察，非核心流程；可於核心穩定後交付。

# 開放問題
- 報告 schema（HTML 結構/分區）是否需固定以利後續程式化解析，或純供人閱讀即可？
- 200 會話上限與「略過過短會話」的閾值（多少 token/訊息算過短）由誰定義？
- 報告是否需支援排除特定專案/目錄（隱私）？
