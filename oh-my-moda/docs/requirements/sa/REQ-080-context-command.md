# 功能說明
`/context` 指令以彩色網格視覺化目前 context window 的使用情況：顯示各類佔用（工具、memory、對話等）的比例、最佳化建議（如哪些工具過度消耗、memory 膨脹），以及接近／超過上限時的警告與可採取的釋放空間指令。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/commands（擷取「`/context [all]`」條目）：
- `/context [all]`：Visualize current context usage as a colored grid. Shows optimization suggestions for context-heavy tools, memory bloat, and capacity warnings. When the conversation exceeds the context window, the output includes a warning showing how far over the limit you are and which command frees space. In fullscreen mode, `/context` collapses the per-item breakdown to keep the grid visible. Pass `all` to expand it.{: .doc}
- `/compact [instructions]` 為互補指令：以摘要釋放 context，可帶 focus 指示。{: .doc}
- 超出上限的錯誤類別見 errors 文件（context-exceeds-token-limit）。{: .doc}

# 使用者故事
作為開發者，我希望隨時看到 context 被什麼佔滿、離上限多遠、該怎麼減壓（compact、清 memory、停用工具），以避免長會話中後段品質下降或直接撞上 token 上限。

# 功能需求 (FR)
- FR-080-01：系統必須實作 `/context`：顯示 context 使用量的分解（至少：system prompt／tools、memory/AGENTS.md、對話歷史、其他），以網格或條狀圖呈現。
- FR-080-02：系統必須顯示容量警示：當使用率超過可設定閾值（建議 80%）時明確警告；超過 100% 時顯示超出量與可釋放空間的指令建議（如 `/compact`；REQ-310 批次 1 合入前不得建議這個指令）。窗口大小依 REQ-310 FR-310-06。
- FR-080-03：系統必須列出 top 佔用項目（如 token 最多的工具輸出、memory 檔案），並給出對應的最佳化建議。
- FR-080-04：`/context all` 必須展開逐項明細（每個工具/檔案/訊息類別的 token 佔用）；預設模式壓縮顯示以維持可讀性（fullscreen 下尤其如此）。
- FR-080-05：輸出必須包含目前模型的 context window 大小與剩餘 token 數。

# 非功能需求 (NFR)
- NFR-080-01：`/context` 計算不得發起 API 請求（僅以本地 token 計數/估算），執行時間 < 200ms。
- NFR-080-02：token 計數需與 API 回報的 usage 一致或誤差 < 5%（同一 tokenizer）。
- NFR-080-03：輸出渲染不得破壞既有對話渲染（grid 以 ANSI/字元繪製，終端寬度不足時降級為列表）。

# 驗收條件（可測試）
- AC-080-01：執行 `/context` 顯示含各類別百分比的網格，總和與「目前已用/上限」一致（誤差 <5%）。
- AC-080-02：在已累積大量工具輸出的會話中，`/context` 列出消耗最高的工具；建議區含可執行的動作（如 `/compact`）。
- AC-080-03：模擬超限（注入 >100% usage 的 mock）時，輸出包含超出量與釋放空間的指令建議。
- AC-080-04：`/context all` 的輸出條目數多於預設模式，且每個條目附 token 數。
- AC-080-05：終端寬度 60 欄時，輸出降級為列表形式且不斷行錯亂。

# 相依
- REQ-009-context-compaction（`/compact` 為建議動作之一）。
- REQ-013-tool-allowlist / 各工具 REQ（工具 token 統計來源）。
- REQ-008-memory（memory 佔用明細來源）。
- REQ-076-statusline（同源的 `context_window.*` 資料可共用）。

# 建議里程碑
M2 — 與 compaction、token 統計同批；屬於長會話可用性的關鍵洞察功能。

# 開放問題
- token 計數採用本地 tokenizer（如 tiktoken 對應）還是 API 回報值為準？（建議：顯示以 API usage 為準，per-item 明細為估算並標註。）
- 是否將 `/context` 結果併入 statusline（`context_window.used_percentage` 已有）而不另開畫面？
- 警示閾值是否可設定（如 `context.warnAt`）？
