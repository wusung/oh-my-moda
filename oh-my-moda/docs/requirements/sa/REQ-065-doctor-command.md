# 功能說明
`claude doctor` 子命令用於診斷 Claude Code 安裝狀態，檢查設定檔、API 連線、遠端控制、自動更新等健康狀態，並輸出診斷報告。

# Claude Code 行為（來源）
基於 `claude doctor --help` 與實際執行輸出：
- `claude doctor`：檢查安裝健康狀態，不需信任提示即可讀取當前目錄的設定檔。{: .claude-help}
- 輸出範圍：版本、提交 hash、平台、路徑、設定安裝方式、搜尋功能、自動更新狀態、API 連線、遠端控制、組織政策、訂閱驗證、功能旗標、Remote Control 可用性。
- 環境變數 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 會禁用非必要流量（如自動更新、API 連線測試）。

# 使用者故事
作為開發者，我希望在遇到 Claude Code 異常時能快速診斷安裝狀態，以便排除設定錯誤或環境問題。

# 功能需求 (FR)
- FR-065-01：系統必須接受 `claude doctor` 命令，輸出安裝健康狀態報告。
- FR-065-02：報告必須包含版本、提交 hash、平台、安裝路徑、設定安裝方式。
- FR-065-03：報告必須檢查搜尋功能、自動更新狀態、API 連線可用性。
- FR-065-04：報告必須檢查遠端控制狀態（連線、訂閱驗證、功能旗標、Remote Control 可用性）。
- FR-065-05：報告必須檢查組織政策與訂閱驗證狀態。
- FR-065-06：環境變數 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 必須被尊重，禁用非必要流量測試。

# 非功能需求 (NFR)
- NFR-065-01：診斷報告生成時間不得超過 5 秒。
- NFR-065-02：報告輸出格式必須一致，易於解析與閱讀。

# 驗收條件（可測試）
- AC-065-01：執行 `ommd doctor` 時，系統應輸出版本、提交 hash、平台、安裝路徑等基本資訊，且無錯誤。
- AC-065-02：執行 `ommd doctor` 時，系統應檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態。
- AC-065-03：執行 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` 時，報告應顯示「Auto-updates: disabled」且不測試 API 連線。
- AC-065-04：報告輸出格式必須與範例一致（每行縮排、標點符號、布林值表示）。