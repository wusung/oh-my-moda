*** Begin File ***
**Task ID:** SA-101-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-100（REQ-081 Usage command）試跑完成並 commit 9931228f（6 個檔案 +508/-2）：新增 usage.rs（SessionUsage、ModelUsage、PromptCacheStats、PricingTable、UsageTracker，內建 list price、受管理 modelPricing 費率覆蓋）、agent.rs/loop_.rs wiring usage_tracker 到 agentic loop、slash_commands.rs 新增 /usage /cost /stats /usage-credits、/clear 歸零 session 用量、lib.rs 公開 usage module、settings.rs 新增 model_pricing；cargo check -p oh-my-moda-agent 與 oh-my-moda-cli 均無錯誤，working tree clean。未實作項目（任務「做到哪算哪」，屬後續里程碑）：plan usage bars、rate-limit 429 last-known、d/w 切換、MCP server breakdown 歸因、statusline cost.* 一致性。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。接續派下一個 Pending 任務 SA-101（REQ-082 Insights command）給 swe-ommd 試跑驗證。
**Scope:** ommd `/insights` 指令：產生關於「使用者如何使用 Claude Code」的本機分析報告（HTML）；掃描本機會話歷史（僅本機），挑選最多 200 個過往未分析的會話進行分析，過短會話自動略過；報告輸出為獨立 HTML 檔至 `~/.claude/usage-data/report.html`，並保留帶時間戳的歷次副本；報告內容涵蓋工作主題分佈、摩擦點（如誤解的請求、產生 bug 的程式碼）、可行的使用建議；標頭須顯示 `analyzed (total)` 數字（如 `200 sessions (412 total)`）；若適用（auto mode 可用且近期未使用），報告附 auto mode 可節省的權限提示估算；報告生成以與一般會話相同的 provider/模型執行，token 計入同一帳戶用量；不上傳除分析請求外的任何資料；逾期檔案（超過 cleanupPeriodDays，預設 30 天）於啟動時清理；HTML 必須為自包含檔案（無外部資源請求），可離線開啟；分析失敗必須明確報錯且不刪除既有報告；`/insights` 的 token 用量計入該會話的 /usage 統計。
**REQ:** docs/requirements/sa/REQ-082-insights-command.md（FR-082-01~06、NFR-082-01~03、AC-082-01~05）
**Acceptance Criteria:** AC-082-01~05（見 REQ-082）：執行 `/insights` 後 `~/.claude/usage-data/report.html` 存在且可離線開啟，內含 analyzed/total 標頭；連續執行兩次，目錄內出現兩份帶時間戳副本，最新檔內容被覆寫；30+ 天前的報告檔於下次啟動時被清理（以 fake mtime 驗證）；會話數多於 200 時，標頭顯示 `200 sessions (N total)` 且 N>200；`/insights` 的 token 用量計入該會話的 /usage 統計。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-101-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-101-swe-ommd.md
*** End File *
