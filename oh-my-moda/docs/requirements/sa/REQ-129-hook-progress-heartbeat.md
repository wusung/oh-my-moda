# 功能說明
Claude Code 2.1.323 起，在 `claude -p` 與 SDK 工作階段中，hook 長時間執行期間會每 30 秒發出一次進度心跳（progress heartbeat），讓 host（例如 Claude Desktop）不會把該回合判定為卡死（hung）而中斷。本 REQ 規範 ommd 在非互動輸出與 SDK 路徑上的對應行為。

# Claude Code 行為（來源）
Claude Code 2.1.323（2026-11-12）changelog，Added 節，逐字原文：

> Added a progress heartbeat every 30 seconds while hooks run long in `claude -p` and SDK sessions, so a host such as Claude Desktop won't end the turn as hung (once it includes this version)

【來源: https://code.claude.com/docs/en/changelog（2.1.323, 2026-11-12）】

補充脈絡（不改寫來源語意）：
- 來源未規範心跳的傳輸格式（SDK 串流事件？stderr？）、首則心跳的時機（進入 hook 即發 or 滿 30 秒才發）、「long」的門檻定義、是否適用所有 hook 類型（command／prompt／agent）、以及互動式工作階段是否也發送；這些列為開放問題，不自行發明。
- 來源明示目的：host 端（如 Claude Desktop）不致把回合判定為 hung。心跳是「讓 host 知道仍在進行」的訊號，不改變 hook 本身的語意或逾時規則。

# 使用者故事
作為在 CI 或 SDK host 中以 `ommd -p` 或 SDK 執行長時間 hook（例如大型測試、長時間掃描）的開發者，我希望 host 在 hook 執行期間持續收到進度訊號，而不是因為長時間無輸出就判定回合卡死並強制中斷，以免長任務被誤殺。

# 功能需求 (FR)
- FR-129-01：在 `-p`／`--print` 與 SDK 工作階段中，當 hook 開始執行時，系統必須在 hook 執行期間每 30 秒發出一次進度心跳，直到該 hook 結束（成功、失敗或逾時）為止。
- FR-129-02：心跳必須涵蓋該回合中所有會長時間執行的 hook（同一回合多個 hook 依序或並行執行時，心跳不得因單一 hook 結束而中斷仍在跑的其他 hook）。
- FR-129-03：心跳僅為進度訊號，不得改變 hook 的逾時、重試、失敗處理與輸出解析行為。
- FR-129-04：心跳內容不得夾帶 hook 的 stdout/stderr 內容或任何可能的敏感輸出；僅表明「仍在進行」與必要的關聯資訊（如 hook 識別）。
- FR-129-05：互動式工作階段不受本 REQ 影響（來源限定 `-p` 與 SDK）；互動模式維持現行行為。
- FR-129-06：心跳發送失敗（例如輸出 pipe 已關閉）不得導致回合中止或 hook 被殺；心跳為 best-effort。

# 非功能需求
- NFR-129-01：心跳發送不得阻塞 hook 進程或模型回合的推進。
- NFR-129-02：心跳間隔穩定在 30 秒（允許小幅計時器抖動），不得密集轟炸 host（即不得遠高於每 30 秒一次）。
- NFR-129-03：心跳機制不得為短 hook（<30 秒）引入可感知的額外負擔；短 hook 完成即正常結束，不要求補發心跳。

# 驗收條件（可測試）
- AC-129-01：測試 hook 腳本 `sleep 75`；以 `-p` 執行含該 hook 的任務；擷取輸出／SDK 事件流，可觀察到至少 2 次心跳（t≈30s、t≈60s），且 hook 正常完成、回合正常結束。
- AC-129-02：測試 hook `sleep 2`；同一擷取方式下，回合正常結束不受心跳機制影響（不要求一定觀察到心跳）。
- AC-129-03：以 mock host 驗證：host 以「30 秒無訊號即判定 hung」的看門狗運作時，執行 75 秒 hook 的回合不被判定為 hung。
- AC-129-04：互動模式啟動相同任務，行為與本 REQ 實作前一致（無新增心跳輸出）。
- AC-129-05：心跳內容檢查：擷取到的心跳不含 hook 的 stdout 內容（以 canary 字串比對）。
- AC-129-06：hook 因逾時被終止時，心跳在 hook 結束後停止，不再繼續發送。

# 開放問題（待確認，不自行決定）
- 心跳的傳輸載體：SDK 串流事件類型？或 `-p` 輸出的特定格式？`--output-format json`／`stream-json` 下如何呈現？
- 首則心跳時機：hook 開始時立即發一次，還是滿 30 秒才首發？
- 「run long」的門檻與來源一致：是否僅 ≥30 秒的 hook 才發（即短 hook 永不發），抑或所有 hook 都從 0 秒起算？
- 適用的 hook 類型範圍：command hooks 之外，prompt hooks、agent hooks、MCP 提供的 hooks 是否同樣適用？
- 心跳是否包含 hook 名稱／事件名等關聯資訊？若有，欄位為何？
- 與 REQ-124（`-p` auto mode 無法核實動作時 is_error/exit 1）的互動：hook 逾時被終止時，心跳停止與 exit code 語意如何銜接？
- host 是否需要版本協商（來源括號「once it includes this version」暗示 host 需支援）？ommd 作為 SDK host 端應如何宣告支援？

# 相依
- REQ-004-hooks.md（hooks 執行模型）
- REQ-012-non-interactive.md（`-p` 非互動輸出路徑）
- REQ-124-print-auto-mode-unchecked-action.md（`-p` 失敗語意，見開放問題）
- REQ-016-debug.md（心跳的可觀測性可能需 debug 輸出支援）

# 建議里程碑
M2 — 與 `-p`／SDK 自動化路徑同批；不影響互動模式預設體驗。
