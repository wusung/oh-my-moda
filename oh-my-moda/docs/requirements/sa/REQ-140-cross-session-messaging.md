# 功能說明
跨會話訊息（cross-session messaging）：一個 Claude Code 會話可以傳送訊息給另一個會話，並以 `ListAgents` 列出可被傳訊的會話。v2.1.224 起支援同機與跨機器傳訊（macOS 與 Linux）；後續版本加入 held／held-for-approval 流程（目標會話以 bypassed permissions 執行時）、`crossSessionInbound`／`dialogExpiry` 設定、`/config` 對應列、`notify_when_idle` 一次性閒置通知、Bedrock／Vertex／Foundry 與關閉 telemetry 時的同機傳訊、「Always deliver」、held 訊息逾時通知、fullscreen 模式下截斷訊息的點擊展開。本 REQ 規範 ommd 對應的跨會話訊息行為。

# Claude Code 行為（來源）
Claude Code changelog，逐字原文（行內 code 的換行已正規化）：

2.1.224（2026-08-07）：

> Added cross-session SendMessage: Claude Code sessions can now message each other, on any of your machines, with ListAgents to discover them (macOS and Linux)

> Added crossSessionInbound and dialogExpiry settings: cross-session messages sent to a session running with bypassed permissions are held for your approval, and messages to other sessions auto-deliver

2.1.232（2026-08-13）：

> Added /config rows for “Dialog expiry” and “Messages from your other sessions” (cross-session inbound accept/hold/refuse)

2.1.236（2026-08-19）：

> Added notify_when_idle to cross-session SendMessage: ask another Claude Code session on this machine to send one notice when it next goes idle — opt-in, one-shot, no polling (macOS and Linux)

2.1.248（2026-08-27）：

> Added cross-session messaging (SendMessage / ListAgents) between sessions on the same machine on Bedrock, Vertex, and Foundry, and when telemetry is disabled

2.1.283（2026-09-25）：

> Added click-to-expand for truncated messages from your other sessions in fullscreen mode

2.1.328（2026-11-19）：

> Added a warning when a message from a session that skips permission prompts may be held and dropped by a cloud session

2.1.329（2026-11-19）：

> [VSCode] Added a notice when a message from another session is held, with a link to the settings file that can allow it

2.1.332（2026-11-25）：

> Added “Always deliver” to the prompt for held messages from other sessions

2.1.333（2026-11-30）：

> [VSCode] Added Deny, Deliver and Always deliver buttons for held messages from other sessions

> Added a notice when a held message from another session expires unanswered

【來源: https://code.claude.com/docs/en/changelog（2.1.224 / 2.1.232 / 2.1.236 / 2.1.248 / 2.1.283 / 2.1.328 / 2.1.329 / 2.1.332 / 2.1.333）】

補充脈絡（不改寫來源語意）：
- 來源只明示：(1) 兩個工具——`SendMessage`（送訊息給另一會話）與 `ListAgents`（列出可傳訊的會話）；(2) 範圍涵蓋「你的機器」之間（on any of your machines），初版限 macOS 與 Linux；(3) 目標會話以 bypassed permissions 執行時，傳入訊息被 held 待核准；否則自動送達；(4) `crossSessionInbound` 控制傳入訊息的處理（accept/hold/refuse 語意見 2.1.232 的 /config 列描述）；(5) `dialogExpiry` 控制 held 對話框的逾時；(6) `notify_when_idle` 為 opt-in、一次性、不輪詢的閒置通知；(7) Bedrock／Vertex／Foundry 與 telemetry 關閉時同機傳訊可用；(8) held 訊息逾時未答覆會產生通知；(9) held 訊息提示提供 “Always deliver”。
- 來源未說明：`ListAgents` 的發現機制與範圍（同帳號？同機？局域網？雲端 relay？）、跨機器傳輸的協議與認證、訊息格式與大小上限、held 訊息的儲存位置與清理、`crossSessionInbound` 與 `dialogExpiry` 的型別、預設值與單位、bypassed permissions 的精確判定（`bypassPermissions` mode？）、`notify_when_idle` 的通知通道、Windows 是否支援、與 agent teams／subagents／Remote Control／Claude Tag 的關係與身分模型。這些列為開放問題，不自行發明。
- 「held」訊息的 UI 細節（VS Code 的 Deny/Deliver/Always deliver 按鈕、2.1.329 的 settings 連結通知）屬 VS Code 專屬；ommd 為終端介面，僅參考其語義（拒絕／送達／恆送），不要求複製 VS Code UI。
- 2.1.332 有一則相鄰條目「a footer line that stays while a flagged message has your session on a different model, until you pick one with /model」——屬於被標記訊息／模型切換，與本 REQ 的傳訊機制不同，不併入本 REQ。
- 2.1.283 的 click-to-expand 限 fullscreen 模式；ommd 若無 fullscreen 渲染模式，該條可降級為開放問題（見下）。
- 本功能與 agent teams（會話內 spawn 的 teammates）不同：跨會話訊息是頂層、獨立會話之間的點對點傳訊。

# 使用者故事
作為同時開多個 Claude Code 會話的使用者，我希望能從一個會話直接傳訊給另一個會話（例如請背景會話回報進度、或把一段上下文交接給另一個會話），對方會話在需要我核准時 hold 住而不是直接執行，訊息過期時有明確提示，而不是靠我複製貼上或輪詢螢幕。

# 功能需求 (FR)
- FR-140-01：ommd 必須提供跨會話傳訊能力：一個會話可對另一個會話送出訊息（`SendMessage` 語義），且提供列出可被傳訊會話的能力（`ListAgents` 語義）。
- FR-140-02：發現範圍至少涵蓋同一台機器上的會話（2.1.248 明示同機可用於 Bedrock／Vertex／Foundry 與 telemetry 關閉時）；跨機器支援依開放問題裁決後實作，未裁決前不得假設存在跨機器傳輸。
- FR-140-03：平台限 macOS 與 Linux；其他平台不得宣稱支援（來源僅明示 macOS and Linux）。
- FR-140-04：目標會話以 bypassed permissions 執行時，傳入的跨會話訊息必須被 held（不執行、不注入），待使用者核准；其他情況自動送達（2.1.224）。
- FR-140-05：必須提供 `crossSessionInbound` 設定，控制傳入跨會話訊息的處理（accept / hold / refuse 三態語意，對應 2.1.232 的 /config 列）。
- FR-140-06：必須提供 `dialogExpiry` 設定，控制 held 訊息提示的存活時間；逾時後該 held 訊息失效，且必須產生「expires unanswered」通知（2.1.333），不得靜默消失。
- FR-140-07：`/config`（或 ommd 對應的設定介面）必須呈現「Messages from your other sessions」與「Dialog expiry」兩列（2.1.232）。
- FR-140-08：held 訊息的提示必須提供「Always deliver」選項（2.1.332）：選擇後，來自同一來源會話的後續訊息自動送達（until 設定變更或會話結束——確切範圍見開放問題）。
- FR-140-09：`notify_when_idle`：寄件方可請求目標會話在其下次進入 idle 時送出一則通知；必須 opt-in、一次性、不輪詢（2.1.236）。
- FR-140-10：來源會話跳過權限提示（skips permission prompts）且目標為雲端會話時，訊息可能被 held 並丟棄——必須有可見警告（2.1.328）。ommd 無雲端會話時此條降級為文件說明，不實作。
- FR-140-11：fullscreen 模式（若 ommd 有）中，他會話截斷訊息必須可點擊展開（2.1.283）；無 fullscreen 模式時此條標記為不適用並在文件說明。
- FR-140-12：VS Code 專屬的按鈕／通知（2.1.329、2.1.333 的 Deny／Deliver／Always deliver 按鈕）不適用於 ommd 終端介面；ommd 的對應互動以 held 訊息提示的按鍵或選項形式提供等價語義。

# 非功能需求
- NFR-140-01：`notify_when_idle` 不得以輪詢實作（原文明示 no polling）；不得增加閒置會話的資源消耗。
- NFR-140-02：跨會話訊息不得繞過任何權限檢查；held 訊息未經核准不得執行、注入或影響目標會話的狀態。
- NFR-140-03：所有 held／dropped／expired 事件必須可觀測（通知或紀錄），不得靜默丟棄。
- NFR-140-04：傳訊功能不得成為未授權的 IPC 通道：預設組態下，未明確啟用跨會話訊息的會話不得被未知來源訊息打擾（預設姿態依開放問題裁決，不得預設為 accept-all）。
- NFR-140-05：跨機器傳訊（若實作）必須加密且需認證（見開放問題）；未實作前不得宣稱支援。

# 驗收條件（可測試）
- AC-140-01：同機兩個 ommd 會話 A、B；A 呼叫 `ListAgents` 可列出 B；A 傳訊給 B，B 收到訊息內文並顯示寄件會話識別。
- AC-140-02：B 以 bypassed permissions 執行時，A 的訊息在 B 端顯示為 held（不執行、不成為對話內容）；B 核准後才送達。
- AC-140-03：`crossSessionInbound=refuse` 時，A 的訊息被拒收且 A 端收到可區分的拒絕回報；`=hold` 時 held；`=accept` 時直接送達。
- AC-140-04：`dialogExpiry` 到期後，held 訊息失效且 B 端出現「expires unanswered」通知。
- AC-140-05：B 在 held 提示選擇「Always deliver」後，A 的後續訊息不再逐則詢問（可觀測的行為差異）。
- AC-140-06：A 以 `notify_when_idle` 傳訊給 B，B 下次進入 idle 時送出恰好一則通知；再次 idle 不再送。
- AC-140-07：telemetry 關閉狀態下，Bedrock／Vertex／Foundry（或同等第三方 provider 設定）上的同機兩會話仍可完成 AC-140-01。
- AC-140-08：拒絕／held／expired 三種結果在 UI 上可互相區分（文案或標記不同）。
- AC-140-09：Windows 上執行時，相關指令與設定明確報「不支援」而非靜默失敗（若決定支援 Windows，則改為通過平台測試）。

# 開放問題（待確認，不自行決定）
- `ListAgents` 的發現機制與範圍：同機靠什麼找到彼此（registry 檔案？socket？process 掃描？）；跨機器「on any of your machines」具體指什麼（同帳號多機？遠端 home？SSH？）；是否需要配對／認證。
- `crossSessionInbound` 的 schema（布林或列舉？accept/hold/refuse 三態？）與預設值；`dialogExpiry` 的型別、單位與預設值。
- bypassed permissions 的精確判定（`--dangerously-skip-permissions`？`bypassPermissions` mode？僅限此模式還是含其組合？）。
- `notify_when_idle` 的通知通道（桌面通知？終端標題？hook？）與內容。
- held 訊息的儲存位置、容量上限、清理時機；「expires unanswered」的確切文案與呈現位置。
- 跨會話訊息是否計入用量／哪一則為計費方；是否寫入會話 transcript。
- 訊息格式與大小上限；是否支援附件／圖片；是否支援結構化 payload。
- 與 agent teams／subagents 的界線與互操作（teammates 是否也出現在 ListAgents？）；與 Remote Control／Claude Tag 的關係。
- Windows 是否列入支援（來源僅明示 macOS and Linux）。
- 2.1.328 的雲端會話 held-and-dropped 語義是否適用 ommd（ommd 目前無雲端會話）；若不適用，FR-140-10 如何落地。
- 2.1.283 的 click-to-expand 是否僅限 fullscreen 模式；ommd 無 fullscreen 時如何處理 FR-140-11。
- 跨機器傳訊的威脅模型與預設姿態（NFR-140-04/05）：是否預設關閉、如何開啟。

# 相依
- REQ-020-interactive.md（互動會話基礎）、REQ-012-non-interactive.md（`-p` 會話是否可收發跨會話訊息需與 PM 裁決）
- REQ-042-session-id.md（會話識別，`ListAgents` 的列舉鍵）
- REQ-124-print-auto-mode-unchecked-action.md、REQ-128-deny-instead-of-prompting.md（permission mode／bypass 語義）
- REQ-097-status-command.md（設定與狀態呈現的 /config 對應列）
- REQ-109-interrupt-hook.md（跨會話中止的相鄰語義，不重疊）

# 建議里程碑
M3 — 跨會話訊息涉及發現機制、權限 held 流程與設定面，面較大；實際排程由 PM 依 backlog 決定。
