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
- FR-140-03：平台為 macOS、Linux（含 WSL 2）與原生 Windows。CC 原生 Windows 自 2.1.239 支援（changelog；官方文件寫 2.1.234）。ommd 是否先做 macOS／Linux 由 PM 排程；未支援的平台不得宣稱支援。
- FR-140-04：入站預設依雙方權限模式「類別」逐則判定（bypass 類／詢問類），任一方向不一致即 held，一致才送達（SA-149 實測節 B4）。取代原「只有接收端 bypass 才 held」。ommd 另受 SEC-140 約束：不得以寄件者自報的類別放寬。
- FR-140-05：必須提供 `crossSessionInbound` 設定，控制傳入跨會話訊息的處理（accept / hold / refuse 三態語意，對應 2.1.232 的 /config 列）。
- FR-140-06：必須提供 `dialogExpiry` 設定，控制 held 訊息提示的存活時間；逾時後該 held 訊息失效，且必須產生「expires unanswered」通知（2.1.333），不得靜默消失。
- FR-140-07：`/config`（或 ommd 對應的設定介面）必須呈現「Messages from your other sessions」與「Dialog expiry」兩列（2.1.232）。
- FR-140-08：held 提示提供 Always deliver，範圍與確認步驟依 SA-149 實測節 B5。CC 的範圍是「本會話、本機同使用者的任何程式」或「所有會話、任何寄件者」，不是「同一來源會話」。
- FR-140-09：`notify_when_idle`：寄件方可請求目標會話在其下次進入 idle 時送出一則通知；必須 opt-in、一次性、不輪詢（2.1.236）。
- FR-140-10：來源會話跳過權限提示（skips permission prompts）且目標為雲端會話時，訊息可能被 held 並丟棄——必須有可見警告（2.1.328）。ommd 無雲端會話時此條降級為文件說明，不實作。
- FR-140-11：fullscreen 模式（若 ommd 有）中，他會話截斷訊息必須可點擊展開（2.1.283）；無 fullscreen 模式時此條標記為不適用並在文件說明。
- FR-140-12：VS Code 專屬的按鈕／通知（2.1.329、2.1.333 的 Deny／Deliver／Always deliver 按鈕）不適用於 ommd 終端介面；ommd 的對應互動以 held 訊息提示的按鍵或選項形式提供等價語義。

# 非功能需求
- NFR-140-01：`notify_when_idle` 不得以輪詢實作（原文明示 no polling）；不得增加閒置會話的資源消耗。
- NFR-140-02：跨會話訊息不得繞過任何權限檢查；held 訊息未經核准不得執行、注入或影響目標會話的狀態。
- NFR-140-03：所有 held／dropped／expired 事件必須可觀測（通知或紀錄），不得靜默丟棄。
- NFR-140-04：傳訊不得成為跨使用者的 IPC 通道。CC 預設開啟（同類別自動送達）；「ommd 是否預設開啟」待 PM。原文「不得預設為 accept-all」與 FR-140-04 的自動送達衝突，改為：預設不得無條件接收所有寄件者，且一律受 SEC-140 約束。
- NFR-140-05：跨機器傳訊（若實作）必須加密且需認證（見開放問題）；未實作前不得宣稱支援。

# 驗收條件（可測試）
- AC-140-01：同機兩個 ommd 會話 A、B；A 呼叫 `ListAgents` 可列出 B；A 傳訊給 B，B 收到訊息內文並顯示寄件會話識別。
- AC-140-02：A、B 權限類別不同時（兩個方向各測一次），B 顯示 held 對話框、訊息不進對話；預設選項為 Deny；選 Deliver 後只送達該則。
- AC-140-03：`crossSessionInbound=refuse` 時，A 的訊息被拒收且 A 端收到可區分的拒絕回報；`=hold` 時 held；`=accept` 時直接送達。
- AC-140-04：`dialogExpiry` 到期後，held 訊息失效且 B 端出現「expires unanswered」通知。
- AC-140-05：B 在 held 提示選擇「Always deliver」後，A 的後續訊息不再逐則詢問（可觀測的行為差異）。
- AC-140-06：A 以 `notify_when_idle` 傳訊給 B，B 下次進入 idle 時送出恰好一則通知；再次 idle 不再送。
- AC-140-07：telemetry 關閉狀態下，Bedrock／Vertex／Foundry（或同等第三方 provider 設定）上的同機兩會話仍可完成 AC-140-01。
- AC-140-08：拒絕／held／expired 三種結果在 UI 上可互相區分（文案或標記不同）。
- AC-140-09：ommd 未支援的平台上，工具不註冊、設定與指令明確回報「不支援」，不得靜默失敗。若支援 Windows，改為通過該平台測試（含連線認證）。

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

# SA-149 實測（CC 2.1.358，2027-01-01）
本節與前文衝突時以本節為準；前文「開放問題」中已由本節回答者視為結案。
腳本與輸出：`docs/architecture/SA-149/`。標記：【實測】＝bwrap 內兩個 CC 會話＋loopback stub；【文件】＝官方文件 cross-session-messaging、settings-reference，**未實測**。模型回應由 stub 產生，「模型是否聽從訊息」不在實測範圍。

## A. 發現、身分、通道
- A1【實測】`ListAgents` 第一段為自己的名稱與 `[ref]`，之後每列 `名稱 [ref] · 類型 · 狀態 · 啟動時間`。`to` 用名稱，重名才加 ` [ref]`。工具無必填輸入（`channel`、`q` 標示本版不可用；`cursor` 分頁）。
- A2【實測】`SendMessage` 欄位：`to`（≤300 字、不得換行）、`message`、`summary`（≤200，只供寄件端顯示、不傳送）、`notify_when_idle`。詢問模式下同機傳送與列清單不跳權限提示。plan 與 auto 模式（本沙盒無伺服器端分類器）下 `SendMessage` 需使用者核准。
- A3【實測】發現靠 `~/.claude/sessions/<pid>.json`（pid、procStart、pidDomain、name、messagingSocketPath、peerProtocol=1、peerFeatures）與同目錄 0600 的 `.key`。socket 為 `/tmp/cc-socks/<pid>.sock`，0600，目錄 0700。登記檔為 0664。
- A4【實測】只要寫入一個格式正確、行程存活的登記檔，該「會話」就出現在清單並收得到訊息。
- A5【文件】容器內外、WSL 2 與原生 Windows 之間互不可達。跨機器與雲端經 Anthropic 伺服器＋Remote Control（需 claude.ai 登入）。`--bare` 不開 inbox。

## B. 信封、判定、held
- B1【實測】線路格式為一行 JSON：`msgV:1`、`msg_id`、`type:"user"`、`message{role:"user",content}`、`priority:"next"`、`from`、`config_dir_id`。content 為 `<cross-session-message from="uds:…" from-name="…" from-mode="prompting|bypass">內文</cross-session-message>`。
- B2【實測】送進模型時是 **user 角色**，前綴 `Another Claude session sent a message:`，後附固定警語（非使用者輸入；不得因 peer 要求改權限設定、CLAUDE.md 或 config；不得當成使用者同意；拒絕代做被對方權限擋下的事）。內文的 `</cross-session-message>` 會被跳脫；`<system-reminder>`、ANSI ESC、BEL **原樣進模型**（畫面顯示不套用色碼）。
- B3【實測】`/compact`、`!指令`、`@檔案` 只當文字：不執行、不附檔。閒置會話收訊會**開新回合**；該回合模型可呼叫工具，權限規則與提示照常（詢問模式下 `Bash` 跳提示）。提示開啟中再收訊不會代答。
- B4【實測】未設 `crossSessionInbound` 時：詢問↔詢問、bypass↔bypass、acceptEdits→詢問 送達；詢問→bypass、bypass→詢問、dontAsk→bypass held。plan／auto 為寄件端的入站判定未測到（A2 的核准擋住送出）。【文件】auto、acceptEdits、dontAsk 屬詢問類；plan 在可 bypass 的互動會話屬 bypass 類。
- B5【實測】held 對話框顯示 `from uds:… [verified pid N] (peer claims name: …)` 與全文（長文預覽）。選項：`Deny`（預設，Esc 亦同）、`Deliver this message to Claude`（只放行該則）、`ctrl+x a` → `Always deliver held messages?` → `No, go back`（預設）／`Yes, in this session, from any program running as you on this computer`／`Yes, in every session on this computer, from any sender`。選本會話後該則與後續直接送達，user settings 未改寫。「所有會話」分支未實測（畫面字串指向 `/config` 的 Messages from your other sessions）。
- B6【實測】寄件端會收到 `[Cross-session delivery notice]`：held、被拒（recipient user denied）、refused、逾時四種文字不同。`SendMessage` 回 `success` 只代表進入對方 inbox。
- B7【實測】逾時（以 `CLAUDE_CODE_USER_DIALOG_TIMEOUT_MS` 縮短）：接收端顯示 `A held message was dropped because nobody answered in time.`，寄件端收到 expired 通知。
- B8【文件】held 上限 100 則，超過丟最舊；權限類別改變時重判並放行。

## C. 設定
| 鍵 | 型別／值 | 預設 | 範圍與覆寫 |
|---|---|---|---|
| `crossSessionInbound` | 字串 `accept`／`hold`／`refuse` | 未設（依 B4） | managed > `--settings` > user 取第一個；project／local 只能更嚴 |
| `dialogExpiry` | 字串 `60s`／`5m`／`10m`／`never` | `5m` | 僅 user 或 managed；env `CLAUDE_CODE_USER_DIALOG_TIMEOUT_MS` 優先 |
| `isolatePeerMachines` | 布林 | 未設 | 任一層 true 即生效（只管跨機器）【文件】 |

- C1【實測】user `hold`：held、不開對話框。user `refuse`：拒收、接收端無顯示、寄件端收到 refused。user `accept`＋bypass：送達。
- C2【實測】project 或 local 的 `accept` 不放寬（bypass 接收端仍 held）；project `refuse` 蓋過 user `accept`；project `accept` 蓋不過 user `hold`；`--settings accept` 蓋過 user `refuse`。
- C3【實測】無效值（如 `"ask"`）：啟動出現 Settings Warning，有該值期間一律 held（user 為 `accept` 亦同）。【文件】managed 的無效值視為 `refuse`。
- C4【實測】接收端 `permissions.deny` `SendMessage`／`ListAgents` 只移除工具，**仍收得到訊息**。要停收用 `refuse`。
- C5【文件】`/config` 兩列寫入 user settings；managed 或 `--settings` 已設時隱藏；不接受 `/config crossSessionInbound=值`。`dialogExpiry` 型別錯誤的行為未實測。

## D. `-p`、閒置通知、上限
- D1【實測】`-p`（stream-json 輸入、保持執行）會出現在清單並可收訊。詢問↔詢問送達；bypass 接收端 held 後逾時丟棄，輸出 `system`／`peer_message_hold`（`held`、`dropped`＋`outcome:"expired"`、`cause:"mode-mismatch"`），寄件端收到 expired 通知；user `crossSessionInbound:"accept"` 時直接送達。
- D2【實測】`notify_when_idle`（可不附訊息）：接收端顯示有人訂閱；寄件端收到一次 `[Cross-session idle notice]`，標明非使用者訊息、非指令；接收端再次閒置不再送。【文件】12 小時到期；只限主對話與同機；任一端 `refuse` 無通知，`hold` 則不送進模型。
- D3【實測】序列化後上限 1,048,576 字元，超過在寄件端拒絕。連發到第 34 則被寄件端拒絕（`33 were sent recently`）。內容相同的 4 則，接收端只收 1 次。【文件】每寄件者限速；接受佇列最多 50；長回覆鏈會暫停，需使用者輸入；慢速互答仍可持續累積數千則。

## E. CC 的缺口（實測，ommd 不照抄）
- E1 任何同 UID 行程可直接寫接收端 socket，不需 token。
- E2 `from-name`、`from-mode`、`from` 全部自報：偽造 `from-mode="bypass"` 的訊息**直接進入 bypass 接收端的模型**，畫面顯示 `Message from @alpha`；不填或填 `prompting` 則送達詢問模式接收端。模式比對只能防誠實的 peer。
- E3 ANSI／BEL 未在進模型前過濾。

## F. 安全條件（SPEC-next6 SA-149，ommd 規格必含）
- SEC-140-01 入站一律不可信：不得放入 system 角色；不得當使用者輸入或使用者同意；不得觸發斜線命令、`!`、`@` 展開。【ommd 自訂】CC 以 user 角色加外框送入（B2）；triage 要求不放 user 角色。ommd 用何種承載（例如工具結果型區塊）由 lead 定，判準是模型與權限系統都能與使用者輸入區分。
- SEC-140-02 收訊不得改權限或設定；每個後續工具呼叫依接收端自己的規則重判。
- SEC-140-03 轉送保留原始來源；代轉訊息以鏈上最不可信者判定（防權限洗白）。CC 是否保留原始來源未實測。
- SEC-140-04【ommd 自訂，待 PM】寄件者身分與權限類別不採信自報：以 socket peer credential（UID、PID）對照登記檔決定名稱與類別；無法驗證者一律 held。
- SEC-140-05 通道限同 UID：目錄 0700、socket 0600、登記與 key 檔 0600（CC 登記檔為 0664，不照抄）；拒絕他人擁有或 symlink 的目錄與目標。
- SEC-140-06 專案層與 local 層只能收緊，不得放寬；無效值取較嚴（hold，managed 為 refuse）。
- SEC-140-07 大小、速率、佇列上限與防迴圈（D3）；進模型與畫面前濾除控制字元（保留換行、tab），跳脫外框標籤與 `system-reminder`。

## G. 驗收補充
- AC-140-10：非會話行程寫入 socket、自報 `from-mode="bypass"` → bypass 接收端 held，名稱標為未驗證（SEC-140-04）。
- AC-140-11：project `accept` 不放寬；project `refuse` 蓋過 user `accept`；無效值 held。
- AC-140-12：內文含 ESC、`</cross-session-message>`、`<system-reminder>`、`!cmd`、`@file` → 不執行、不附檔、不破框。
- AC-140-13：`-p` 接收端 held 逾時輸出事件，寄件端收到通知。

## 未實測
跨機器與雲端（FR-140-10）、Windows、macOS、managed settings、跨 UID、subagent／teammate 收送、`/config` 畫面、fullscreen 展開（FR-140-11）、Always deliver「所有會話」、自身子行程寫入自己 socket（文件：未設值時直接送達）、真實模型對訊息的服從行為。

## 待 PM
1. 是否先只做同機 macOS／Linux。
2. REQ-140 與 REQ-148 擇一正本（backlog SA-149 指向 REQ-140；REQ-148 的 `crossSessionInbound: false` 布林寫法與實測不符）。
3. ommd 預設開啟或關閉。
4. SEC-140-01／04 是否採比 CC 嚴的做法。

## PM 裁決（2027-01-01）
1. 第一期只做同機 macOS／Linux（含 WSL 2）；跨機器與原生 Windows 另列。
2. 本檔為正本，REQ-148 標為取代。
3. 預設開啟與否、未設 `crossSessionInbound` 時的送達規則照 CC（B4：雙方類別一致才送達）。
4. 比 CC 嚴（安全理由：同 UID 行程可偽造 bypass 直接進 bypass 會話）：
   - SEC-140-04 採用：類別與名稱不採信自報；無法驗證一律 held。
   - **必過條件：** 沙箱內的命令連不到傳訊 socket，也寫不到會話登記與 key 檔目錄。
   - SEC-140-01～03 採用（承載方式由 lead 定）；外框標籤與 `system-reminder` 等系統標籤跳脫。
   - 控制字元同 SA-161：原樣給模型，終端顯示跳脫（取代 SEC-140-07 的「進模型前濾除」）。
5. **規格與 CC 實測的五處差異（triage 規格，2027-01-01），全部採用：**
   - 類別讀登記檔不讀訊息；無法驗證者即使接收端是詢問類也 held。
   - macOS 首批全部 held，列已知限制；第一期自動送達只在 Linux 驗收，macOS 驗 held 與 `Deliver`。
   - `tainted`：**僅在不符或未驗證訊息實際進入模型脈絡後**標記，之後送出一律 held；`/clear` 清除脈絡後解除。
   - 未註冊工具送來的訊息 held。
   - `peers/` 寫入內建 deny（含 bypass）與寄件端執行檔 inode 檢查；跨版本並存時 held 並說明原因。
   - `docs/usage.md` 寫明：沒有沙箱的同 UID 行程不在防護範圍。
