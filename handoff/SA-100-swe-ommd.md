*** Begin File ***
**Task ID:** SA-100-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-099（REQ-080 Context command）試跑閒置超過 10 分鐘：ommd 僅閱讀 memory 工具 invoke 與 cli lib.rs 模組宣告，未產出任何程式碼變更（git status 乾淨，git log main..HEAD 無輸出，未 commit），試跑無結論。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本，無 HTTP 402/Error/panic。依閒置處理，接續派下一個 Pending 任務 SA-100（REQ-081 Usage command）給 swe-ommd 試跑驗證。
**Scope:** ommd `/usage` 指令（別名 /cost、/stats）：顯示 Session 區塊——預估花費（USD）、API/牆鐘時長、行數增刪、分模型用量（含 cache 讀寫）；有可用 pricing 時以 list price 計價，managed settings 含 modelPricing 時改用其費率並於輸出標註；Prompt cache 行（requests、命中率、misses 含最後 miss 時間與 recache tokens、expected rebuilds、warm/cold 與 TTL；無 API cache 回報時顯示 `no prompt caching reported by the API`）；訂閱方案 plan usage bars（5 小時/7 天視窗），rate limit 時顯示最後已知數據＋`Showing last-known usage`（限 60 分鐘內）並支援 `r` 重試；plan usage breakdown 按資源（skill/subagent/plugin/MCP server）歸因近期用量，列出 share ≥10% 者，d/w 切換 24h/7d、數字標明為本機近似；`/cost` 與 `/stats` 為 `/usage` 別名；`/usage-credits` 於非互動模式（`-p`）不得送出請求（印出提示即止）；`/clear` 後 Session 區塊歸零，與 statusline 的 cost.* 欄位一致；不發新的計費 API 請求（僅讀本機統計與 rate-limit 端點），開啟時間 < 300ms；花費數字明確標示為估算（非帳單依據）。
**REQ:** docs/requirements/sa/REQ-081-usage-command.md（FR-081-01~07、NFR-081-01~03、AC-081-01~05）
**Acceptance Criteria:** AC-081-01~05（見 REQ-081）：執行若干輪對話後 `/usage` 顯示非零花費、對應模型名稱與 token 分解，`/clear` 後再跑顯示歸零；modelPricing 設 0.5 折後 Estimated cost 顯示為 list-price 的 50% 且標註 `configured rates`；模擬 usage 端點 429 且本機有 30 分鐘內快照 → 顯示 Last-known 區塊與快照年齡，無快照 → 顯示明確錯誤而非空白；設定已知高用量 MCP server 後 breakdown 列含該 server 且 share ≥10% 行被列出，d/w 切換視窗；`/cost` 輸出與 `/usage` 相同內容，非互動 `claude -p "/usage-credits"` 不送出任何網路請求（以 mock 驗證）。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-100-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-100-swe-ommd.md
*** End File *
