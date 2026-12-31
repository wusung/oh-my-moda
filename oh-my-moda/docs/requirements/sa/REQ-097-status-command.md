# 功能說明
`/status` 開啟設定介面（Settings）的 Status 分頁，顯示版本、模型、帳號與連線狀態；在背景會話中額外顯示 session kind（attached / unattended / interactive）。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/status`：Open the Settings interface on the Status tab, showing version, model, account, and connectivity. A `Session kind` row reads `background job · attached` or `background job · unattended` in a background session, and `interactive` in any other session. Works while Claude is responding.{: .doc}
- 與 `/tasks`、`/usage` 同列為「可在 Claude 回應進行中立即執行」的指令（不排入回合結束後）。{: .doc}
- 來源 https://code.claude.com/docs/en/commands （2026-12-31 讀取）。

# 現況（ommd，2026-12-31）
- main 已有互動模式 `/status`（`oh-my-moda/crates/oh-my-moda-cli/src/interactive/status_view.rs`，PR #1100）。沒有 Settings 介面，以文字逐列輸出；`Session kind` 固定為 `interactive`（:122）；`-p` 回 `/status isn't available in this environment.`。
- 回應進行中輸入仍排隊。立即執行在分支 `SA-116-swe-20262790`（`f1fe1ead7`），尚未合入；該分支只在固定底部區使用中且模型回合進行中時立即執行，逐行輸出模式與 `/compact` 等其他等待維持排隊（缺口）。
- 背景會話（`--background`）沒有可以輸入 `/status` 的地方，`background job` 兩個值目前不會出現（缺口）。

# 使用者故事
作為使用者，我想一眼確認目前用的是哪個模型/版本、帳號與連線是否正常，以及這是互動會話還是背景任務，而不需要翻設定檔或外部工具。

# 功能需求 (FR)
- FR-097-01：系統必須實作 `/status`，目標是開啟 Settings 介面的 Status 分頁。Settings 介面完成前以文字逐列輸出（lead 裁決）：`Version`、`Session name`（有命名時）、`Session ID`（不保存時為 `not saved`）、`Directory`、`Session kind`、`Model`、`Provider`、`Account`、`Connection`（最後一列，其他列先顯示）。不得印出金鑰、標頭值、網址中的帳號密碼與查詢字串。
- FR-097-02：必須含 `Session kind` 列，值為 `background job · attached`、`background job · unattended`（背景會話，依是否有終端機附加）、或 `interactive`（其餘會話）。現階段只會出現 `interactive`，見現況。
- FR-097-03：`/status` 必須在 Claude 回應進行中立即執行（不排隊至回合結束）。
- FR-097-04：資料須即時讀取（版本為執行檔版本；模型為目前生效模型；連線狀態為即時檢查），不得只讀快取舊值——除非離線，離線時須明確標示「無法檢查」而非顯示假綠燈。

# 非功能需求 (NFR)
- NFR-097-01：開啟 Status 分頁不得中斷進行中的回合；關閉後 UI 完全恢復。
- NFR-097-02：連線檢查逾時 5 秒（ommd 自訂），逾時顯示 `unknown (no response within 5s)`，不得卡住 UI。

# 驗收條件（可測試）
- AC-097-01：`/status` 顯示版本（與 `--version` 一致）、目前模型別名/ID、帳號識別、連線狀態；離線時連線欄顯示失敗/未知而非成功。
- AC-097-02：一般互動會話顯示 `Session kind:  interactive`。背景會話的兩個值在背景會話可輸入 `/status` 後驗收，現階段不驗。
- AC-097-03：固定底部區使用中、模型回合進行中輸入 `/status` → 立即顯示，回合不中斷、模型請求數不增加。逐行輸出模式目前排隊到回合結束（缺口，不作為通過條件）。
- AC-097-04：連線端點 6 秒才回應 → `Connection` 為 `unknown (no response within 5s)`（對照：立即回應 → `OK`）；其他列在連線結果之前已顯示。

# 相依
- REQ-084-agent-view（background session 狀態語彙）。
- REQ-022-betas / 設定介面（Settings 介面框架）。
- REQ-001-version（`--version` 一致性）。

# 建議里程碑
M3 — 小型 UX 指令，與設定介面同批。

# 開放問題
- Status 分頁完整欄位清單（除 version/model/account/connectivity/session kind 外是否有更多，如訂閱方案、區域）文件未述明，需實測 claude.ai 版面或實測 CLI 後補充。

# 變更紀錄
- 2026-12-31：回填 lead 裁決（handoff/REQ-backfill-20261231-sa.md B 段）：文字輸出與欄位、5 秒連線檢查、`Session kind` 現況、立即執行範圍。新增現況與 AC-097-04，修訂 FR-097-01、02、NFR-097-02、AC-097-02、03。
