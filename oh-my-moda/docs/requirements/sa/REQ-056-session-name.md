# 功能描述
--name <name> 選項允許用戶為當前會話設置一個顯示名稱，這個名稱會顯示在提示框、/resume 選擇器和終端標題中。

# Claude Code 行為（含來源）
當指定 `--name <name>` 時，Claude Code 會將給定的名稱設為當前會話的顯示名稱。此名稱會顯示在提示框（prompt box）、/resume 選擇器中以及終端視窗的標題。如果同時啟動了雲端會話，此名稱也會用於命名雲端會話。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個同時管理多個 Claude Code 會話的開發者，我想要能夠為每個會話設置有意義的名稱，這樣我就可以在 /resume 選擇器或終端標題中快速識別和選擇我想要的會話，而不需要記住複雜的會話 ID。

# 功能需求 (FR)
FR-056-01: 系統必須接受 `--name` 選項後跟隨的名稱值
FR-056-02: 系統必須將指定的名稱用作當前會話的顯示名稱
FR-056-03: 顯示名稱必須出現在提示框、/resume 選擇器和終端標題中（修訂 2026-12-05：/resume 選擇器依賴 REQ-010-session-resume，該 REQ 尚未實作；SA-056 驗收以提示框＋終端標題為準，/resume 部分於 REQ-010-session-resume 完成後併驗）
FR-056-04: 如果啟動了雲端會話，系統必須使用該名稱來命名雲端會話

# 非功能需求
NFR-056-01: 設置顯示名稱不應該顯著增加啟動時間
NFR-056-02: 功能應該適當處理空名稱或過長名稱的情況
NFR-056-03: 顯示名稱應該與會話的其他屬性（如 ID）獨立但可關聯

# 驗收條件（可測試）
AC-056-01: 執行 `ommd --name "mysession" --interactive`（或 `ommd --name "mysession" --session-id <uuid>`）進入互動模式後，提示框應該顯示 "mysession"（修訂 2026-12-05：原 AC 以 `--print` 為驗證路徑，但 --print 不進入互動迴圈、無提示框可言，原文與 REQ 本文「顯示在提示框」不一致；改為互動路徑）
AC-056-02: 執行 `ommd --name "mysession" --session-id <uuid>`（或 `--interactive`）後，session store 中該會話的 `name` 欄位應為 "mysession"（修訂 2026-12-05：ommd 無 `agents` 子命令，且 FR-056-01..04 無任何一條要求列表介面；原 AC-056-02 為無 FR 支撐的孤兒驗收條件，改為可驗證之 store 持久化檢查；若未來需要會話列表／`ommd agents`，另立新 REQ）
AC-056-03: 執行 `claude --name "mysession"` 後，終端視窗的標題應該包含 "mysession"
AC-056-04: 在雲端模式下，使用 `--name` 應該會將雲端會話命名為指定名稱

# 修訂紀錄
- 2026-12-05（PM，依 lead handoff SA-056-redo-pm 與 docs/acceptance/SA-056.md ACCEPTANCE FAIL）：AC-056-01 改為互動模式驗證；AC-056-02 由 `claude agents` 列表改為 session store `name` 欄位檢查（無 `agents` 子命令）；FR-056-03 標註 /resume 選擇器依賴 REQ-010-session-resume。AC-056-04 與 NFR-056-02 之修復由 swe-1058 實作，PM 不介入。

# 相依
- 會話管理系統（必須能夠存儲和關聯會話的顯示名稱）
- 顯示/介面系統（必須能夠在 UI 中顯示會話名稱）

# 建議里程碑
M2 - 這是一個會話管理增強特性，建議在基礎會話功能穩定後添加

# 開放問題
- 顯示名稱應該允許什麼樣的字符？是否有長度限制？
- 是否應該允許使用 `--name` 而不同時指定其他會話選項？
- 如果多個會話使用相同的名稱，系統應該如何處理衝突？
- 是否應該提供查看或編輯現有會話名稱的方式？