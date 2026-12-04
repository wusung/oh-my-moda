# 功能說明
`/status` 開啟設定介面（Settings）的 Status 分頁，顯示版本、模型、帳號與連線狀態；在背景會話中額外顯示 session kind（attached / unattended / interactive）。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/status`：Open the Settings interface on the Status tab, showing version, model, account, and connectivity. A `Session kind` row reads `background job · attached` or `background job · unattended` in a background session, and `interactive` in any other session. Works while Claude is responding.{: .doc}
- 與 `/tasks`、`/usage` 同列為「可在 Claude 回應進行中立即執行」的指令（不排入回合結束後）。{: .doc}

# 使用者故事
作為使用者，我想一眼確認目前用的是哪個模型/版本、帳號與連線是否正常，以及這是互動會話還是背景任務，而不需要翻設定檔或外部工具。

# 功能需求 (FR)
- FR-097-01：系統必須實作 `/status`：開啟 Settings 介面的 Status 分頁，至少顯示：版本、目前模型、帳號（登入身分）、連線/連線狀態。
- FR-097-02：Status 分頁必須含 `Session kind` 列，值為 `background job · attached`、`background job · unattended`（背景會話，依是否有終端機附加）、或 `interactive`（其餘會話）。
- FR-097-03：`/status` 必須在 Claude 回應進行中立即執行（不排隊至回合結束）。
- FR-097-04：資料須即時讀取（版本為執行檔版本；模型為目前生效模型；連線狀態為即時檢查），不得只讀快取舊值——除非離線，離線時須明確標示「無法檢查」而非顯示假綠燈。

# 非功能需求 (NFR)
- NFR-097-01：開啟 Status 分頁不得中斷進行中的回合；關閉後 UI 完全恢復。
- NFR-097-02：連線檢查逾時 ≤ 5 秒，逾時顯示「未知/逾時」而非卡住 UI。

# 驗收條件（可測試）
- AC-097-01：`/status` 顯示版本（與 `--version` 一致）、目前模型別名/ID、帳號識別、連線狀態；離線時連線欄顯示失敗/未知而非成功。
- AC-097-02：背景會話中 `/status` → `Session kind` 為 `background job · attached`（有終端機附加）或 `background job · unattended`；一般會話顯示 `interactive`。
- AC-097-03：Claude 回應進行中輸入 `/status` → 立即開啟 Settings（不等回合結束）。

# 相依
- REQ-084-agent-view（background session 狀態語彙）。
- REQ-022-betas / 設定介面（Settings 介面框架）。
- REQ-001-version（`--version` 一致性）。

# 建議里程碑
M3 — 小型 UX 指令，與設定介面同批。

# 開放問題
- Status 分頁完整欄位清單（除 version/model/account/connectivity/session kind 外是否有更多，如訂閱方案、區域）文件未述明，需實測 claude.ai 版面或實測 CLI 後補充。
