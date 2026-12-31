# 功能描述
**狀態：作廢（PM 2027-01-01）。** 與 REQ-143 重複，以 `REQ-143-skill-background-run.md` 為準；下文僅供查閱。
Skill 背景執行功能允許在 Desktop／cloud／Remote Control 中執行中的 skill 可「Run in background」（第三方提供者除外）；`background: false` frontmatter 使該 skill 留在對話中。

# Claude Code 行為（來源）
Claude Code 2.1.337 changelog：
> Desktop／cloud／Remote Control 中執行中的 skill 可「Run in background」（third-party provider 除外；`background: false` frontmatter 使該 skill 留在對話中）。

# 使用者故事
作為 skill 開發者或進階用戶，我希望能夠將某些長時間運行的 skill 放在背景中執行，這樣他們不會佔據主要的對話介面並影響我與 ommd 的互動。同時，我想要有選項讓某些 skill 必須留在對話中（透過 `background: false` frontmatter），以確保它們的輸出或互動不會被遺失或忽略。

# 功能需求 (FR)
- FR-151-01：ommd 必须支援 skill 的背景執行功能，允許符合條件的 skill 在不阻塞主要介面的情況下運行。
- FR-151-02：第三方提供者的 skill 應該被排除在背景執行功能之外（基於安全考量）。
- FR-151-03：当 skill 的 frontmatter 包含 `background: false` 時，ommd 必须確保該 skill 留在對話中而不會被移到背景執行。
- FR-151-04：当 skill 的 frontmatter 沒有指定 `background` 或明確設置為 `background: true` 時（且不是第三方提供者），ommd 應該允許該 skill 在背景中執行。
- FR-151-05：背景執行的 skill 仍應該能夠產生輸出和記錄日志，只是不會在主要對話介面中即時顯示。
- FR-151-06：用戶應該能夠查看和管理正在背景執行的 skill（例如透過特定的命令或介面）。

# 非功能需求
- NFR-151-01：背景執行的實現不應該導致顯著的資源消耗増加或系統效能下降。
- NFR-151-02：skill 在背景和前景執行之间的切換應該是平穩的，不應該導致狀態遺失或不一致。
- NFR-151-03：該功能應該與現有的 skill 系統和介面保持良好的相容性。

# 驗收條件（可測試）
- AC-151-01：執行一個沒有指定 `background: false` 且不是第三方提供者的 skill，應該能夠觀察到該 skill 在背景中執行（不會阻塞主要介面）。
- AC-151-02：執行一個明確設置了 `background: false` frontmatter 的 skill，應該能夠觀察到該 skill 留在對話中並繼續在主要介面中顯示輸出。
- AC-151-03：執行一個第三方提供者的 skill（無論其 frontmatter 設置為何），應該被阻止在背景中執行，應該留在對話中。
- AC-151-04：背景執行的 skill 仍應該能夠完成其預定的任務並產生預期的輸出或副作用。
- AC-151-05：用戶應該能夠透過特定命令（如 `/tasks` 或類似功能）列出正在背景執行的 skill。
- AC-151-06：用戶應該能夠透過適當的介面或命令來停止或管理正在背景執行的 skill。

# 開放問題（待確認，不自行決定）
- 如何定義和識別「第三方提供者」的 skill？
- 背景執行 skill 的輸出和日志應該如何被處理和存儲？
- 用戶介面中應該如何最好地呈現和管理正在背景執行的 skill？
- 是否應該對背景執行的 skill 數量或資源使用設置限制？
- 應該如何處理背景執行 skill 的異常或錯誤情況？
- 是否應該提供選項來讓用戶將背景執行的 skill 重新拉回到前景？

# 依賴
- REQ-007-skills.md（skill系統基礎功能）

# 建議里程碑
M3 — 範圍聚焦於skill執行行為的修改，依賴現有skill系統；實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據Claude Code changelog撰寫。