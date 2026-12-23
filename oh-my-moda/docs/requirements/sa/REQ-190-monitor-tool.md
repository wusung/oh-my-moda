# 功能說明

Claude Code 提供內建 **`Monitor` 工具**：在背景執行一個監看（watch），把每一行輸出（或每個 WebSocket 訊息）即時回饋給模型，讓模型在對話進行中就能對事件反應，不必暫停對話輪詢。Permission：Yes（與 Bash 相同規則）。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取，Monitor tool 節）】

兩種模式（擇一，不可同時）：

1. **指令監看**：執行一個 shell 指令，其 stdout 每行作為一個事件回饋；Claude 通常自行撰寫小型監看腳本（tail log、輪詢 CI 狀態、watch 目錄變更、長跑腳本輸出）。工具套用與 Bash 相同的 permission 規則（`Bash(...)` allow/deny/ask 規則涵蓋 Monitor 指令）。
2. **WebSocket 監看**：直接連線 `ws://`／`wss://`，每則文字訊息＝一個事件；`ws` 輸入欄位：`url`（必填，僅 ws/wss、無內嵌憑證、純 ASCII）、`protocols`（選填，合法 subprotocol token、不可重複）。二進位訊息不轉發（以 `[binary frame, <n> bytes]` 佔位）；單一訊息 > 1 MiB → 監看結束；socket 關閉 → 監看結束並回報 close code。

共通語意：

- **期限（deadline）**：每個監看皆有期限——預設 5 分鐘、上限 30 分鐘；`-p`（單次非互動）上限 10 分鐘。到期時監看結束、模型收到一則通知，可自行重新啟動。
- `TaskStop` 可提前取消；終止 subagent 其啟動的監看一併停止。
- 指令監看的 permission：與 Bash 相同（`Bash(...)` 規則生效；auto mode 下由 classifier 審查，`Monitor` 本身的 broad allow rule 會被放置一旁）。
- WebSocket 監看：無 `Monitor` allow 規則 → 先提示；auto mode 由 classifier 決定；`Bash` 全工具 deny/ask 規則同樣涵蓋（含 v2.1.319+ 對 ask/deny 的涵蓋時效）。**被拒絕的位址**：private／link-local／雲端 metadata 位址（含解析到這些位址的主機名）、`sandbox.network.deniedDomains` 中的主機、`allowManagedDomainsOnly` managed 設定下的非允許清單主機。proxy 背後由 proxy 決定可達性（CC 不檢查 proxy 解析後的位址）。
- 最低版本：Bedrock／AWS／Vertex／Foundry 或 `DISABLE_TELEMETRY`／`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 環境下，需 v2.1.310+；Windows 需 Git Bash。
- 可用外掛宣告隨外掛自動啟動的 monitors（plugin `monitors`）。

ommd 現況：`KNOWN_TOOLS` 保留 `monitor` token，但**無 Monitor 工具、無背景程序管理（無 bashoutput/killbash 實作）、無 WebSocket client、無監看生命週期（期限／取消／subagent 連動）**。ommd 的 `Agent` 支援 `isolation:worktree` schema 但未落地；背景執行基礎設施整體缺位。

# 使用者故事

作為 ommd 使用者，我希望交代「盯著這支 log，出現 ERROR 就修」或「等 CI 跑完告訴我結果」後，ommd 能在背景持續觀察並在事件發生時主動插話，而不必我手動輪詢或讓 session 空等；並且這種背景執行受與 Bash 相同的權限控管、有明確的最長期限、隨 session 結束而停止。

# 功能需求 (FR)

- FR-190-01（工具定義）：新增內建 `Monitor` 工具。輸入 schema：`{ command?: string, ws?: { url: string, protocols?: string[] }, timeout_ms?: integer }`；`command` 與 `ws` 互斥且必填其一。`timeout_ms` 上限 1,800,000（30 分）；`-p` 模式上限 600,000（10 分）；缺省 300,000（5 分）。
- FR-190-02（指令監看）：以與 Bash 工具相同的 shell 與啟動方式（REQ-320 FR-320-01～06；Windows 為 Git Bash）執行 `command`；stdout **每行**作為一個事件推入事件佇列；stderr 行數併入同一佇列（前綴 `[stderr]`？見 OQ-3）或僅記錄——見 OQ-3；非零結束 → 終止監看並回報 exit code。
- FR-190-03（WebSocket 監看）：連 `ws.url`；文字訊息 → 每則一個事件；二進位 → `[binary frame, <n> bytes]` 佔位事件；單一訊息 > 1 MiB → 自動結束並通知模型；socket close → 結束並回報 close code；handshake 逾時 10 秒。
- FR-190-04（SSRF 防護）：`ws.url` 必須 `ws://`／`wss://`、無 userinfo、純 ASCII、無空白；禁止 private／link-local／loopback／CGNAT／雲端 metadata（169.254.169.254 等）及其 DNS 解析結果；`sandbox.network.deniedDomains`（若 ommd 已有）一併拒絕；managed `allowManagedDomainsOnly` 時僅允許 managed 清單。連線前解析並檢查，解析失敗視為拒絕。
- FR-190-05（權限）：Monitor 指令監看沿用 Bash permission 規則（`Bash(cmd:*)`、deny 優先、ask 提示；auto mode classifier 審查）；WebSocket 監看：無 `Monitor` allow 規則 → 提示；`Bash` 類 deny 規則存在 → 呼叫即拒（對齊 CC「Monitor runs Bash so Bash deny rules apply」）。`deny` 清單命中 → 拒絕。
- FR-190-06（期限與停止）：每個監看記錄 `started_at`／`deadline`；期限到 → 自動結束＋模型收到一則通知（可重新啟動）；`TaskStop`（或 ommd 對應機制）可提前結束；subagent 結束時其監看一併結束；session 結束時全部結束。
- FR-190-07（事件交付）：事件以 **tool_result 之外的非同步事件** 注入對話（ommd 若無事件通道，見 OQ-2——退而求其次為將事件累積至監看結束後回傳）；每事件附 `{monitor_id, seq, stream|ws, line|message}`；TUI 顯示監看狀態列（運行中／已結束＋原因）。
- FR-190-08（觀測與清理）：`/tasks` 或等價命令列出進行中監看（id、command/url、剩餘時間）；可個別停止；session 結束不遺留孤兒程序（kill process group）。
- FR-190-09（外掛 monitors）：若 ommd 未來支援 plugin `monitors` 宣告，Monitor 為其執行後端；本 REQ 不含 plugin 載入。
- FR-190-10（平台）：Linux/macOS 一線支援；Windows 需 Git Bash（對齊 CC）；Bedrock/Vertex/Foundry/telemetry-off 無功能差異（ommd 無 telemetry 強制問題；Windows 需 Git Bash 之限制照抄）。

# 非功能需求

- NFR-190-01：單 session 並行監看數上限（建議 8，可設定）；超過請求 → 錯誤並提示停止現有監看。
- NFR-190-02：事件速率限制：每秒 ≤ 50 行／監看；超出 → 合併為單一 `[N lines dropped/coalesced]` 事件，避免淹沒模型 context。
- NFR-190-03：監看程序不得以 session 終端為 controlling tty（背景化執行）；寫入 stdout pipe 斷裂 → 監看結束。
- NFR-190-04：WebSocket 實作不引入重依賴（沿用現有 HTTP client stack 的 ws 能力，或評估 `tungstenite`；見 OQ-4）。
- NFR-190-05：SSRF 檢查須在**連線當下**且**每次重連**（如有重連機制）重新執行。

# 非目標（本 REQ 不做）

- plugin `monitors` 自動啟動（FR-190-09 僅預留）。
- Monitor 的 `/tasks` UI 精修、歷史回看。
- 以 Monitor 實作 cron／定時（屬 REQ-088 範圍）。
- Webhook／入站 HTTP server（ommd 不開連接埠）。
- WebSocket 雙向互動（僅單向收；需要送訊息另走其他工具）。

# 驗收條件（可測試）

- AC-190-01：`command="for i in 1 2 3; do echo line$i; sleep 0.2; done"` → 模型在 5 秒內收到 3 個事件（line1..3），隨後收到結束通知。
- AC-190-02：`timeout_ms=1000`、指令為 `yes` → 1 秒左右收到期限通知；程序被終止；無殘留子程序。
- AC-190-03：`ws={url:"ws://127.0.0.1:PORT/"}`（測試 server 推送 3 則文字訊息後關閉）→ 3 個事件＋close 通知。
- AC-190-04：`ws.url="ws://169.254.169.254/latest/meta-data"` → 拒絕（SSRF），不建立連線；`ws://localhost`/私有網段同理；`ws://user:pass@host/` → 拒絕（userinfo）。
- AC-190-05：`timeout_ms=99999999` → clamp 至 30 分（或回錯，依 OQ-1 裁決）；`-p` 模式下 clamp 至 10 分。
- AC-190-06：`Bash` deny 規則 `Bash(*)` 存在 → Monitor 呼叫被拒；無 deny → 指令監看走與 Bash 相同提示；`Monitor` 無 allow 規則時 WebSocket 監看先提示。
- AC-190-07：TaskStop／subagent 結束 → 對應監看終止、無殘留。
- AC-190-08：ws 送出單則 2 MiB 訊息 → 監看結束並通知；二進位訊息 → 收到 `[binary frame, …]` 佔位。
- AC-190-09：`-p` 模式下未給 `timeout_ms` → 期限 10 分；超過後模型收到結束通知且 process 正常結束。
- AC-190-10：每秒 > 50 行輸出 → 後續事件被合併為 `[N lines coalesced]`，context 未被灌爆。

# 開放問題

- OQ-1【Lead】：`timeout_ms` 超上限時——clamp 到上限（CC 文件未明言）或回 error？建議 clamp＋debug log。
- OQ-2【Lead】：事件注入通道——ommd 現無 CC 式非同步事件通道；v1 建議：事件累積至監看結束／達上限／模型下一輪 tool 呼叫邊界時，作為系統訊息注入；需與 REQ-088（cron）共用事件注入基礎設施？建議併入同一基礎設施設計。
- OQ-3【Lead】：stderr 行處理——併入事件（加前綴）或僅 log？建議併入並加 `[stderr]` 前綴。
- OQ-4【Lead】：WebSocket 依賴選擇（`tokio-tungstenite` vs 現有 stack）；若引入新依賴需 Lead 核准。
- OQ-5【PM】：監看事件是否產生通知（REQ-185 Notification）？建議不納入 v1。
- OQ-6【PM】：並行監看上限 8 是否合理；`-p` 模式預設是否允許 Monitor？建議允許（上限 10 分）。
- OQ-7【Lead】：proxy 環境（`HTTPS_PROXY`）下 ws 連線是否走 proxy 及 Host 檢查語意（CC：不檢查 proxy 解析結果）；建議對齊 CC 並文件化。
- OQ-8【PM】：plugin `monitors` 是否排入後續里程碑（依賴 plugin 系統）？

# 相依

- REQ-001（工具框架）、REQ-153（permission 模式/classifier）、REQ-116（deny/allow 規則）、REQ-154（TUI 事件顯示）、REQ-088（cron 排程；事件注入基礎設施共用）、REQ-185（Notification，OQ-5）、REQ-189（worktree 隔離下 Monitor 的 cwd 語義——session cwd 即監看工作目錄）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/monitor.rs`（新）、背景程序管理（新）、`crates/oh-my-moda-config`（`timeout_ms` 上限、併發上限）、TUI 監看狀態列。

# 建議里程碑

待 PM 裁決（建議 M3，排在背景執行基礎設施之後；可與 REQ-088 併批）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-24：FR-190-02 的 shell 由 `sh -c` 改為與 Bash 工具相同（REQ-320）。
- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（Monitor 工具列（Permission: Yes）、Monitor tool 節：指令監看／WebSocket 監看、期限 5 分預設／30 分上限／`-p` 10 分、TaskStop 取消、Bash 規則涵蓋、Windows 需 Git Bash、Bedrock/Foundry/telemetry-off 需 v2.1.310+、plugin monitors）、WebSocket 細節（ws://wss://、protocols、1 MiB 上限、close code、二進位佔位、無 Monitor allow 規則先提示、auto mode classifier、Bash deny/ask 規則涵蓋、SSRF 拒絕清單、proxy 行為），2026-12-05 讀取。ommd 現況：`KNOWN_TOOLS` 保留 `monitor`／`killbash`／`bashoutput` token；無 Monitor 工具、無背景程序管理、無 WebSocket client；REQ-088／REQ-090 已涵蓋 cron／雲端排程但與 Monitor（事件驅動）不同。
