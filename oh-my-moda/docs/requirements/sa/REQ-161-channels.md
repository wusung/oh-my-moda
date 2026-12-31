# 功能描述

為 ommd 引入 **Channels**：外部 MCP server 經 stdio 將 `notifications/claude/channel` 事件推入執行中會話，使 Claude 能於使用者離開時即時反應（CI 失敗、監控告警、聊天訊息）。Channel 可為單向（僅推播）或雙向（chat bridge，以 reply tool 回傳）；宣告 permission capability 的 channel 可將 tool 核准請求轉送遠端，由遠端回覆 verdict。對標 Claude Code channels（research preview）。

背景：channels 是 MCP 協定之上的一層薄約定（experimental capability `claude/channel`），不依賴模型端點——moda／任一 OpenAI 相容端點皆適用，ommd 現無此能力；README 總表已於 2026-12-05（60ffb9b）新增本功能列（狀態：未實作）。與既有 MCP（REQ-005，工具被動呼叫）、跨會話訊息（REQ-140，ommd↔ommd）、排程（REQ-088/090）不同：channels 是**外部系統主動推入當前會話**的入站路徑。與 REQ-158（agent teams）、REQ-160（workflows）正交。

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源 1：https://code.claude.com/docs/en/channels.md
來源 2：https://code.claude.com/docs/en/channels-reference.md

## 定位與啟用

> "A channel is an MCP server that pushes events into your running Claude Code session, so Claude can react to things that happen while you're not at the terminal. Channels can be two-way: Claude reads the event and replies back through the same channel, like a chat bridge. Events only arrive while the session is open…"

> "Channels are in research preview. They require Anthropic authentication through claude.ai or a Console API key, and are not available on Amazon Bedrock, Google Cloud's Agent Platform, or Microsoft Foundry. Team and Enterprise organizations must explicitly enable them."

> "Being in `.mcp.json` isn't enough to push messages: a server also has to be named in `--channels`."

> "During the research preview, `--channels` only accepts plugins from an Anthropic-maintained allowlist, or from your organization's allowlist if an admin has set `allowedChannelPlugins`… To test a channel you're building, pass it to `--dangerously-load-development-channels`… The flags work even though they aren't listed."

> "In non-interactive mode with `-p`, tools that need terminal input, such as multiple-choice questions and plan mode approval, are disabled so the session never stalls waiting for input."

## Channel 協定（reference 原文要點）

> "Your server needs to: 1. Declare the `claude/channel` capability so Claude Code registers a notification listener 2. Emit `notifications/claude/channel` events when something happens 3. Connect over stdio transport."

Server constructor 欄位（`capabilities.experimental['claude/channel']`＝`{}` 即註冊 listener；`capabilities.experimental['claude/channel/permission']`＝`{}` 表示可收 permission relay、`false`／省略表示不接收（v2.1.234 前把 `false` 當已宣告）；`capabilities.tools={}` 啟用雙向 reply tool；`instructions` 連線時交付模型作為 context）。

> "`notifications/claude/channel` with two params: `content` (string) — the event body；`meta` (`Record<string,string>`, optional) — each entry becomes an attribute on the `<channel>` tag. Keys must be identifiers: letters, digits, and underscores only. Keys containing hyphens or other characters are silently dropped."

> "The event arrives in Claude's context wrapped in a `<channel>` tag. The `source` attribute is set automatically from your server's configured name: `<channel source=\"webhook\" severity=\"high\" run_id=\"1234\">…</channel>`. Claude Code doesn't acknowledge notifications. Events queue into the session and are processed in order. If several notifications arrive while Claude is busy, they're delivered together on the next turn and Claude handles them as a group."

> "Relay covers tool-use approvals like `Bash`, `Write`, and `Edit`. Project trust and MCP server consent dialogs don't relay; those only appear in the local terminal."

> "Claude Code v2.1.234 and later sends permission requests only to servers it registered as channels for the session."

Permission relay 線上格式：
- 出站 `notifications/claude/channel/permission_request`：`{request_id（5 個 a–z 小寫字母、不含 l）, tool_name, description（永不含指令本身；model 未給時為常數 `Run shell command`）, input_preview（tool 參數的 JSON 形顯示文字，依 top-level 欄位分鍵）}`。
- Client 端（v2.1.211+）在 relay 前處理 `description`／`input_preview`：中和方向覆寫／不可見／引號形似字元、空白摺疊為單一空格、整體上限 3,500 code points（超出保留頭尾＋`⋯ N code points elided ⋯` 標記）；`input_preview` 對每個 top-level 欄位各套 3,500 上限並保留 JSON 結構引號；v2.1.234+ 無法安全序列化的值以 `(value unserializable)` 代替；credential 樣式的 token（API key／PAT 等）遮罩為 `[REDACTED]`（含 key 名一併遮罩；含 shell 語法／路徑／URL 字元的 span 不遮罩；無可辨識前綴或含空白的私鑰不遮罩）。
- 入站 verdict：`notifications/claude/channel/permission`（`{request_id, behavior: 'allow'|'deny'}`）；僅當 request_id 對應未結案請求才生效；本地 terminal 與遠端同答時先到先贏；verdict 不影響後續呼叫。
- Server 端責任：送出 permission relay 前必須先完成 sender 授權（allowlist／pairing）；`yes <id>`／`no <id>` 格式（regex 例：`^\s*(y|yes|n|no)\s+([a-km-z]{5})\s*$`，i flag）由 server 自理。

## 發送端 gating（官方立場）

> "An ungated channel is a prompt injection vector. Anyone who can reach your endpoint can put text in front of Claude." Gate on the **sender's identity**（如 `message.from.id`），不是 room/chat id；官方 plugins 以 pairing code 引導 bootstrap allowlist。

## 組織層控制（managed settings）

| Setting | 用途 |
| :- | :- |
| `channelsEnabled` | 總開關；true 才能有任何 channel 投遞訊息（含 development flag）；未設定時 claude.ai Team/Enterprise 預設阻擋，Console（API key）預設允許（如 org 有 managed settings 則阻擋至設為 true） |
| `allowedChannelPlugins` | 取代 Anthropic 預設允許清單；空陣列＝全擋；僅當 `channelsEnabled: true` 時生效 |

# 現況（ommd，2026-12-05 實測）

- `grep -ri -E 'claude/channel|notifications/claude|channelsEnabled|allowedChannelPlugins|--channels' crates/ docs/` 無命中（`crates/oh-my-moda-agent/src/history.rs` 與 `rust-toolchain.toml` 的 "channel" 命中與本功能無關：toolchain channel／內部通道）。
- ommd MCP 支援（REQ-005）未實作；無 `--channels` 旗標、無 channel 註冊路徑、permission 系統無「遠端 relay」概念（既有 permission prompt 僅本地 terminal）。
- moda 端點與 Anthropic 無關：channels 的 client 端行為全為本機實作，**不依賴 Anthropic 認證**；官方 plugins（Telegram/Discord/iMessage）對 ommd 僅為「任意宣告 channel capability 的 MCP server」。

# 使用者故事

作為長時間無人值守執行 ommd 的使用者，我希望 CI 失敗、監控告警或聊天訊息能直接推進我開著的會話，並在 tool 需要核准時把提示轉發到我的手機，讓我能遠端 allow／deny，而不必守在終端機前。

# 功能需求 (FR)

## A. 啟用與註冊
- FR-161-01：新增 `--channels <spec>...`（可重複；空白分隔，例：`--channels server:webhook`）。`server:<name>` = 以 MCP 設定中的 server 名稱註冊（**一期唯一支援形式**）；`plugin:<name>@<marketplace>` = 經 plugin 系統取得的 channel（**二期**；OQ-6 裁決）。**一期實作 `--channels plugin:...` 時必須明確報錯「plugin channels 於二期支援」，不得靜默忽略、不得誤註冊。**
- FR-161-02：僅 `--channels` 明列的 server 註冊 channel listener；`.mcp.json` 存在不足以啟用（照抄 CC）。startup 顯示 channels 通知行（已註冊清單）；未註冊者若宣告了 channel capability，顯示原因（未列入 `--channels`）。
- FR-161-03：`--dangerously-load-development-channels <spec>...`（OQ-3 裁決：沿用 CC 名稱，不 ommd 化）：bypass allowlist，僅限本地互動開發；**在 `-p`／SDK 模式下被忽略並警告**（照抄 CC）。
- FR-161-04：channel 判定＝MCP server 於 `initialize` 回應中宣告（協定 2026-07-28 的連線沒有投遞路徑，不註冊並顯示原因；CC 實測） `capabilities.experimental["claude/channel"] = {}` 才註冊；未宣告者其工具照常可用、無任何 channel 行為。org 政策阻擋時顯示原因且不註冊（照抄 CC 行為：server 照常連線、工具可用、事件不投遞）。
- FR-161-05：`notifications/claude/channel` 處理：params `{content: string, meta?: Record<string,string>}`；`meta` key 僅收 [A-Za-z0-9_]，其餘靜默丟棄；`meta` 各成對值成為 `<channel>` tag 屬性（插入順序＝物件序）；`source` 屬性由 ommd 依 server 名稱自動填入；meta 中任何大小寫的 `source` 鍵丟棄。`meta` 任一值非字串、`meta: null`、`content` 非字串 → 整則丟棄並記 debug log。屬性值跳脫 `& < > " '`，換行原樣。body 原樣進入 `<channel source="…" …>…</channel>` 標籤。
- FR-161-06：注入語意：channel 事件作為 user-role 訊息注入會話，標籤為內容前綴；事件入佇列依序處理；會話忙碌（含工具執行中）時併批、回合結束後以 user 角色送出（不以 system 角色插入回合中）；回合後與閒置投遞都附不可信警語。事件觸發 `UserPromptSubmit` hook。ommd 不回覆 MCP notification ack（協定無 ack）；送達確認由 channel server 自行以 reply tool 實作。事件在插入前不得截斷或改寫 `content`（除 tag 屬性轉義與 NFR-161-04 的結束標籤跳脫外）。
- FR-161-07：注入的 `<channel>` 標籤對模型呈現為單一訊息區塊；`instructions` 欄位（server 提供）於連線時注入為 context（與 CC 一致），用於教模型如何處理事件與何時呼叫 reply tool。
- FR-161-08：多 channel 併存：`--channels a b` 多個；事件匯入同一佇列，以 `source` 屬性區分；不設跨 channel 的順序保證（單一 server 內有序即足夠）。

## B. 雙向與 reply tool
- FR-161-09：雙向＝標準 MCP 機制：server 宣告 `capabilities.tools={}` 並實作 tools（如 `reply`）；ommd 照一般 MCP tools 處理（REQ-005），不設 channel 專屬 tool 路徑。permission 提示等同其他 MCP tool。

## C. Permission relay
- FR-161-10：若 server 宣告 `capabilities.experimental["claude/channel/permission"] = {}`（物件；`false` 或缺省＝不接收 relay），且該 server 已以 `--channels` 啟用、本會話有 terminal 權限提示開啟：ommd 額外送出 `notifications/claude/channel/permission_request`，params 四欄位：`request_id`（5 字母，小寫 a–z 去 l、隨機）、`tool_name`、`description`、`input_preview`。
- FR-161-11：`description`／`input_preview` 送出前淨化（對齊 CC v2.1.211／v2.1.234）：(a) 中和 directional override、不可見字元、引號／角括號形似字元；(b) 空白 run 摺疊為單一空格；(c) 每值上限 3,500 code points，超出保留頭尾並插入 `⋯ N code points elided ⋯`；`input_preview` 對每個 top-level 欄位分別套用，並保留 JSON 結構引號；(d) 疑似 provider credential（API key／PAT 樣式）遮罩為 `[REDACTED]`，key 名一併遮罩；含 shell 語法／路徑／URL 字元的 span 不遮罩；無法辨識前綴或含空白者不遮罩；(e) 無法安全序列化的 top-level 值以 `(value unserializable)` 取代（其餘欄位不受影響）。
- FR-161-12：入站 verdict：`notifications/claude/channel/permission`，`{request_id, behavior:"allow"|"deny"}`。僅 request_id 命中未結案請求時生效；否則靜默丟棄。本地 terminal 與遠端 verdict 同答先到先贏，另一方關閉。verdict 僅影響該次呼叫，不影響後續。
- FR-161-13：relay 範圍：僅 tool-use 審批（Bash／Write／Edit 等）；**folder trust 與 MCP server consent 對話框不 relay**（照抄 CC）。僅已 opt-in（`--channels`）且宣告 capability 的 server 收得到 permission_request（v2.1.234+ 語意）。**不對工具類別設限**——不新增 `channelRelayAllowTools` 之類機制；高風險操作（如 `Bash` 任意指令）亦不例外。經 channel 遠端批准之操作風險由部署者以 server 端 sender allowlist 自負，文件須明示此風險（OQ-4 裁決：照抄 CC，不分類）。
- FR-161-14：relay 送出同時本地 dialog 保持開啟；遠端與本地皆可應答；遠端應答後本地 dialog 關閉並記錄（log 含 request_id 與來源 channel）。

## D. 安全邊界
- FR-161-15（紅線）：文件明示：channel server 的 sender gating 是 server 端責任（依 sender identity 而非 room/chat id；pairing 為官方建議 bootstrap）；未 gating 的 channel＝prompt injection 向量；ommd 文件須含此警示與建議設定。ommd client 不嘗試驗證遠端 sender。
- FR-161-16（紅線）：`<channel>` 注入內容一律視為不可信輸入；工具呼叫仍走完整 permission 流程（permission mode × allow/deny/ask 矩陣）；bypassPermissions 下 channel 事件可觸發任意工具——文件明示風險。**ommd 不新增 per-event 權限降級機制、不新增「channel 事件免權限」捷徑**；channel 事件觸發的 turn 與一般 user 輸入套用同一 permission 矩陣（OQ-5 裁決：照抄 CC，不降權）。`-p` 與 stream-json 不投遞 channel 事件（照 CC 2.1.358 實測）。
- FR-161-17：`--dangerously-load-development-channels` 在 `-p`／SDK 模式忽略並警告（照抄 CC）。
- FR-161-18：組織層控制（OQ-2 裁決）：`channelsEnabled`（總開關；關閉時所有 channel 不註冊、事件不投遞、startup 警告）與 `allowedChannelPlugins`（允許清單，取代預設）由 **managed settings** 承載——載體為 managed 設定檔，位置依 REQ-051 FR-051-06（系統檔優先於環境變數；唯讀、managed 優先序）。語意：未設定時**預設允許**（對齊 CC Console API-key 組織行為；ommd 無 claude.ai 帳號體系，Team/Enterprise 預設阻擋不適用）；managed 明示 `false` 則全擋。`allowedChannelPlugins` 空陣列＝全擋，且僅當 `channelsEnabled=true` 時生效（一期無 plugin 分發，此鍵僅為預留；隨二期 plugin 支援生效）。managed settings 載入失敗時沿用 REQ-118 fail-visible 語意：略過＋啟動警告（警告含檔案路徑＋原因類別，不含設定值），channels 視為未設定（預設允許）——session 級 `--channels` 顯式 opt-in 為主安全邊界，不因 org 層解析失敗而改變此邊界。不下放 user/project 層。

## E. 可觀測性與診斷
- FR-161-19：`/mcp` 面板 channel server 顯示 channel 狀態（connected/failed；failed 時附 stderr 尾行）；`/debug` 或等效模式輸出 channel 註冊紀錄（照抄 CC `--debug` 行為）。
- FR-161-20：startup banner／通知行列出已註冊 channels；因 allowlist／org 政策未註冊者顯示原因（照抄 CC 語意）。
- FR-161-21：permission relay 的 request／verdict 寫入 session log（含 request_id、tool_name、behavior、來源 channel；**不含** input_preview 原文中的 secret——沿用 FR-161-11 遮罩結果）。

# 非功能需求 (NFR)

- NFR-161-01：channel server 為獨立進程（MCP stdio）；ommd 不內嵌任何 chat SDK、不新增外部 runtime 依賴；任何語言實作的 MCP channel server 皆可用。
- NFR-161-02：每個 channel 事件的處理不得阻塞輸入迴圈。佇列上限：**單一 session 100 則（常數）**；滿佇列時 **drop-oldest** 並寫 warn log（事件價值隨時間衰減，即時性優先於完整性）；**單一 assistant turn 併批投遞上限 20 則**，超過分多輪投遞；**session 關閉時未處理事件丟棄並記錄**（不阻塞關閉、不錯誤退出）。佇列上限與併批上限之調整須經 PM 核可（OQ-7 裁決）。
- NFR-161-03：permission relay 的 request_id 空間 ≥ 26^5、碰撞時拒絕重複發出（同 id 不得同時兩個未結案請求；重複 id 的 verdict 一律丟棄——照抄 CC 語意）。
- NFR-161-04：`content` 內的 channel 結束標籤在 `<` 後插入反斜線：比對不分大小寫，`<` 後與 `/` 後可有空白（含 Tab），全形 `＜` 視同 `<`（輸出為 ASCII `<`），標籤名中夾零寬字元仍算（零寬字元保留）。`</channel-x>`、`</channel_x>`、`</channels>`、開始標籤 `<channel …>`、`<system-reminder>`、ANSI 控制碼原樣進模型（終端顯示時跳脫 ANSI）。tag 結構由 ommd 產生，body 不得被解析為 ommd 內部控制序列；文件載明 content 為 untrusted data。
- NFR-161-05：效能：N 個 channel、每秒 M 則訊息下，注入延遲 < 100ms（不計 model 處理）；記憶體不隨 backlog 線性無界成長（NFR-161-02 佇列上限）。

# 驗收條件（可測試）

- AC-161-01：以 mock channel server（stdio MCP、宣告 `claude/channel`）經 `--channels server:mock` 啟動，server 送 `notifications/claude/channel`（content="build failed"、meta `{severity:"high"}`）→ ommd 會話出現 `<channel source="mock" severity="high">build failed</channel>`，且模型收到後產生回應。
- AC-161-02：未以 `--channels` 列名同一 server → 啟動正常、其工具可用、事件不投遞、startup 不顯示 channel 通知。
- AC-161-03：server 未宣告 `claude/channel` capability → 不註冊、事件不投遞、無錯誤。
- AC-161-04：忙碌中連發 3 則事件 → 全部於同一後續 turn 以單一或連續 user 訊息呈現、順序與送信序一致。
- AC-161-05：雙向：server 宣告 `tools:{}` 並實作 `reply`；模型呼叫 reply 工具 → server 收到 tools/call，會話中正常顯示工具結果。
- AC-161-06：permission relay：server 宣告 `claude/channel/permission`；觸發需核准的工具（如 Write）→ remote 收到 `permission_request`（request_id 5 字母）；回 `yes <id>` → 工具放行；回 `no <id>` → 拒絕；錯誤 id／重複 id → 丟棄且本地 dialog 不受影響；遠端勿答時本地照常可批准。
- AC-161-07：`input_preview` 淨化：含 `‮`（RLO）、tab、4000 code points 字串、疑似 `sk-...` token → 分別驗證中和／摺疊／截斷加 `⋯ N code points elided ⋯`／`[REDACTED]`；無法序列化值（circular）→ `(value unserializable)`。
- AC-161-08：sanitizer 不得遮罩含 `/`、`/tmp/x`、URL 的一般字串；含 shell 語法（`rm -rf /`）的欄位不遮罩（照抄 CC 之「mask 不得掩蓋指令本身」）。
- AC-161-09：folder trust 與 MCP consent 對話框僅本地出現、不觸發 permission_request。
- AC-161-10：`-p` 與 stream-json 下，不論 `--channels` 或 `--dangerously-load-development-channels`，server 送出的事件都不進模型請求，行程不因等事件延長；開發旗標在非 TTY 被忽略並於 stderr 警告（警告為 ommd 自訂，CC 無訊息）。
- AC-161-11：org 政策（FR-161-18／OQ-2）：managed settings 未設定 → channel 可註冊（預設允許）；`channelsEnabled=false` → 全部 channel 不註冊＋startup 警告；managed settings 整檔解析失敗 → 依 D-414 中止啟動；`channelsEnabled` 型別錯誤視為 `false`。（`allowedChannelPlugins` 正面驗收隨二期 plugin 分發落地後補上；一期可驗證「`channelsEnabled=true`＋空 `allowedChannelPlugins` 不影響 `server:` 形式註冊」。）
- AC-161-12：惡意 content（含 `</channel>` 字串、巨量 meta、非識別字元 meta key）→ 模型收到的訊息只有一個未跳脫的 `</channel>`（結尾那個）、非識別 meta key 被丟棄、無崩潰、無注入 ommd 控制序列。
- AC-161-13：`/mcp` 面板顯示 channel server 為 connected；kill server → 面板顯示 failed 並附 stderr 尾行；事件不再投遞。
- AC-161-14：permission relay log（FR-161-21）含 request_id/tool_name/behavior，且不含未遮罩 secret。
- AC-161-15：一期 `--channels plugin:foo@marketplace` → 明確報錯「plugin channels 於二期支援」；該 spec 不註冊、不靜默忽略；同一命令列中的 `server:` spec 不受影響。

# 裁決紀錄（2026-12-05，PM 裁決 SA-161；handoff/SA-161-pm-ruling.md）

條件式核准立項（M3，實驗性；backlog 已登錄 SA-161，commit 8cb276a）。無 Gate 1。派工前置：REQ-005（MCP transport）落地並驗收＋本文件依裁決修訂合入 main；未滿足前不得派工。全 OQ 結案：

- OQ-1（產品線／里程碑）：**納入產品線，M3 實驗性**。預設行為照抄 CC：僅 `--channels` 顯式列名者註冊、不預設啟用、文件標示 research preview。不另設 ommd 專屬開關；若日後評估應整體剔除，另案變更單提出。
- OQ-2（org 控制）：`channelsEnabled`（總開關）與 `allowedChannelPlugins`（允許清單；空陣列＝全擋；僅 `channelsEnabled=true` 時生效）由 **managed settings** 承載（檔案位置依 REQ-051 FR-051-06；唯讀、managed 優先序）。未設定→預設允許（對齊 CC Console API-key 組織行為；ommd 無 claude.ai 帳號體系，Team/Enterprise 預設阻擋不適用）；managed 明示 `false`→全擋。載入失敗→依 D-414（整檔損壞中止啟動）；型別錯誤視為 `false`（2027-01-01 改）。不下放 user/project 層。詳見 FR-161-18、AC-161-11。
- OQ-3（旗標命名）：**沿用 CC 名稱** `--channels` 與 `--dangerously-load-development-channels`（ommd 無命名衝突；與 CC 肌肉記憶一致）。`-p`／SDK 下 development flag 忽略並警告（FR-161-03／17 照抄）。
- OQ-4（relay 權限面）：**照抄 CC，不分類**。不新增 `channelRelayAllowTools`，不對工具類別設限；relay 僅 tool-use 審批；folder trust 與 MCP consent dialog 不 relay（FR-161-13 紅線不變）。安全邊界＝`--channels` opt-in＋server 端 sender gating（FR-161-15）＋first-answer-wins＋request_id 比對（FR-161-12）＋managed settings 總開關（OQ-2）。文件明示：經 channel 遠端批准高風險操作之風險由部署者以 sender allowlist 自負。
- OQ-5（注入暴露面／prompt injection）：**照抄 CC，不加 per-event 權限降級**。`<channel>` 以 user-role 注入為 CC 既定語意；ommd 不發明降權機制（降權會使 channel 事件觸發的工具呼叫偏離既有 permission 矩陣，且無法與 CC 對齊測試）。安全邊界＝FR-161-15（sender gating 為 server 責任、文件警示）＋FR-161-16（不可信輸入、完整 permission 矩陣、bypassPermissions 風險明示）＋不註冊未列名 server（FR-161-02）。**FR-161-15／16 紅線不得放寬；不得在 FR 中新增「channel 事件免權限」捷徑。**
- OQ-6（plugin 分發）：**一期僅 `server:<name>`；`plugin:<name>@<marketplace>` 列二期**。一期 `--channels plugin:...` 明確報錯「plugin channels 於二期支援」，不得靜默忽略或誤註冊（AC-161-15）。前置：ommd plugin 系統成熟度（現多個 plugin 相關 REQ 仍 Pending）。二期另案裁決。
- OQ-7（佇列策略）：ommd 自定（CC 未規範）：**單一 session 佇列上限 100 則（常數）；滿佇列 drop-oldest＋warn log；單一 assistant turn 併批投遞上限 20 則，超過分多輪；session 關閉時未處理事件丟棄並記錄（不阻塞關閉、不錯誤退出）**。NFR-161-02 依此驗收；佇列／併批上限日後調整須 PM 核可。
- OQ-8（moda 關係）：**不做**任何 moda 平台整合。Channel 為純本機功能；moda 不管控 channel 清單、不代管 pairing、不做任何雲端仲介。與 REQ-156／157 的「端點未知數」不同類，此為「不做」裁決而非暫緩。

# 依賴

- REQ-005（MCP 基礎：stdio transport、capability 協商、tools 發現）— 硬依賴。**現況（2026-12-05 實測）：`crates/oh-my-moda-agent/src/tool/mcp.rs` 明示「no MCP transport is implemented in this build」；SA-052 僅驗證 `--mcp-config` allow-list 閘門語意，不涵蓋 transport。派工前置＝REQ-005 transport 落地並驗收（或 Lead 提出等價拆分方案並經 PM 認可）；未滿足前不得派工。**
- REQ-006／權限系統（permission mode × allow/deny/ask 矩陣、bypassPermissions）— relay 的本地落點。relay 落點即既有矩陣，不新增審批通道。
- REQ-066（`/mcp` 子命令，SA-086 Pending）、REQ-132（`/mcp` 面板 Server message 列，SA-131 Pending）— **FR-161-19 不硬依賴二者**：可先以最小實作呈現（channel server 連線狀態＋failed stderr 尾行），完整面板對齊隨 SA-086／SA-131 落地。
- REQ-011（settings）— 已 Done；OQ-2 的 managed settings 載體即現成層（檔案位置依 REQ-051 FR-051-06），無需新載體。
- REQ-154（渲染層）— FR-161-19 不依賴（無專用 UI）；不阻塞。
- REQ-118（managed hooks fail-visible 語意）— managed settings 載入失敗時的警告語意依據（FR-161-18）。
- 與 REQ-140（跨會話訊息）、REQ-158／REQ-160 正交，可並行設計。

# 里程碑

**M3（實驗性；2026-12-05 PM 條件式核准，SA-161；backlog 已登錄，commit 8cb276a）**。無 Gate 1 端點未知數（不依賴 Anthropic 認證；純 MCP 本機協定）。**派工前置（PM 裁決 (d)）**：(1) 本文件依裁決修訂並合入 main；(2) REQ-005（MCP transport）落地並驗收；(3) Lead 排程 SA-161 於 REQ-005 之後，並併同回報 REQ-158／SA-160 前置（REQ-035／REQ-158 進度、JS runtime 實測選型、REQ-154 進度）。未滿足前不得派工。與 REQ-158／REQ-160 正交，可並行設計；M2 不動。

# 變更紀錄
- 2026-12-23：managed 設定檔的位置改為引用 REQ-051 FR-051-06（FR-161-18、OQ-2、依賴；PM 同意）。

# CC 2.1.358 實測（sa 2027-01-01，`docs/architecture/SA-161/`）

互動 TUI、bwrap 斷網；拋棄式 HOME 的旗標快取設 `tengu_harbor=true`（未設時顯示「Channels are not currently available」）。

- 送進模型為 user-role：`<channel source="srv" severity="high" k2="x&quot;&gt; &lt;y" source="spoof">\n<content>\n</channel>`。閒置時直接開回合，畫面顯示 `← srv: …`。
- 屬性值跳脫 `"`、`<`、`>`；含 `-` 的 meta key 丟棄。**meta 的 `source` 沒有被擋**，會出現第二個 `source` 屬性（ommd 建議丟棄，比 CC 嚴，待 pm）。
- **PM 裁決（2027-01-01）：丟棄 meta 的 `source` key**（比 CC 嚴；理由：channel 伺服器可藉第二個 `source` 屬性冒充其他來源）。併入 FR-161-05；AC-161-12 增加：meta 含 `source` → 標籤只有一個 `source`，值為伺服器名稱。
- `content`：結束標籤變形 `</CHANNEL>`、`</Channel >`、`< /channel>`、`</channel\n>`、`</channel foo>` 都被跳脫；`</channels>` 在本次輸出中未加反斜線。控制字元（ESC）原樣；`@a.txt` 不附檔；`` !`touch x` `` 不執行。
- `--channels server:srv` →「server: entries need --dangerously-load-development-channels」，不註冊。開發旗標啟動時有確認框。
- 協定 2026-07-28 的伺服器：「channel messages from "srv" are unavailable: this connection's protocol version has no channel delivery path」。
- 未測：`-p`、忙碌時併批、permission relay、外掛 channel、組織政策。

# PM 裁決（2027-01-01，第一批）

- **`--channels server:<名>` 不需開發旗標即可註冊（維持本 REQ；已知偏離 CC）。** 理由：CC 的旗標要求是為了落實 Anthropic 核可清單，ommd 沒有該清單；第一期只支援 `server:`，且開發旗標在 `-p` 依 FR-161-17 忽略，照 CC 會使 `-p` 完全沒有 channel。使用者在命令列指名即為同意；組織以 `channelsEnabled` 關閉。
- 開發旗標：互動出確認框、非 TTY 忽略並警告。
- 沒給 `--channels` 時靜默；給了旗標但伺服器未列名才顯示原因。
- `content`＋`meta` 超過 100 KB 整則丟棄並警告（不截斷；比 REQ 原「無上限」嚴，防資源耗盡）。
- `-p` 不為等事件延長行程。
- managed 載入失敗依 D-414 規則（整檔損壞中止啟動），取代 AC-161-11 的「略過＋警告」；`channelsEnabled` 型別錯誤視為 `false`。
- SA-209 併入 SA-161。

# CC 2.1.358 補測：安全與投遞（sa 2027-01-01，`docs/architecture/SA-161/` 的 `probe4`～`probe7`）

開發旗標 `--dangerously-load-development-channels server:srv`、stdio stub、功能旗標以拋棄式快取開啟（設 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 時顯示 `Channels are not currently available`）。

## 跳脫與屬性
| 輸入 | 送給模型 |
|---|---|
| `</channel`、`</CHANNEL\t>`、`</channel/>`、`< / channel`、`</ channel`、`<\t/channel` | 在 `<` 後插 `\` |
| 全形 `＜/channel>` | 變成 ASCII `<\/channel>`（正規化後跳脫） |
| `</chan<零寬空白>nel>` | 照樣跳脫，零寬字元保留 |
| `</channel-x>`、`</channel_x>`、開始標籤 `<channel …>` | 不動 |
| ANSI 控制碼、`<system-reminder>` | **原樣進模型** |
| meta 值的 `& < > " '` | `&amp; &lt; &gt; &quot; &apos;`（值內含 `"></channel>` 無法跳出屬性） |
| meta 值的換行、CR、Tab | **原樣**保留在屬性內 |
| meta 鍵 `SOURCE`、`Source`、`source` | **全部輸出**（`source="srv"` 後又出現 `source="s3"`） |
| meta 鍵 `1a`、`é` | 丟棄；`_u`、`a_1` 保留 |

- meta 任一值非字串、`meta: null`、`content` 非字串：**整則丟棄**，使用者看不到訊息（僅 debug log `Invalid params`）；連線仍可用，下一則照常投遞。
- capability `claude/channel` 非物件（`true`、字串）：**整個 MCP server 連線失敗**。

## 投遞
| 情境 | 結果 |
|---|---|
| 閒置連發 30 則 | 併成一個請求，30 個區塊 |
| 工具執行中 | 工具結果之後插入一則 **`system` role** 訊息：`A message arrived from srv while you were working:` ＋區塊＋「非使用者訊息、視為不可信資料」的警語；兩則併在同一訊息 |
| 回應串流中（無工具） | 回合結束後自動開新回合，role `user`，只有區塊、**無警語** |
| 大小 | 200 KB、2 MB 單則完整送出，未見上限或截斷 |
| server 送出後結束 | 已收事件正常處理 |
| 不存在的 server | 橫幅 `server:nope · no MCP server configured with that name`，會話照常 |
| `-p`、stream-json（開發旗標、`--channels`、兩者併用） | server 有送通知，**模型收不到**；stderr 無訊息。核准清單內的外掛 channel 在 headless 是否投遞未測 |
| hook | 事件觸發 `UserPromptSubmit`，`prompt` 為整個區塊（忙碌情境實測） |

## 只有事件的會話
存檔：`user`、`isMeta: true`、`origin: {kind:"channel", server}`、`promptSource: "system"`。`--resume` 清單標題顯示 `(session)`；rewind 顯示 `Nothing to rewind to yet.`。

## 對 triage 預設的影響
- 「content＋meta 超 100 KB 整則丟棄」比 CC 嚴（CC 2 MB 照收），屬偏離，維持。
- 建議 ommd 比 CC 嚴（待 pm）：剝除 ANSI 控制碼、丟棄任何大小寫的 `source` 鍵、回合後投遞也附不可信警語。
- 仍未測：非 stdio 傳輸、permission relay、外掛 channel、組織政策訊息。

**PM 裁決（2027-01-01，補測後；與上文衝突時以本段為準）：**
- ANSI 與 `<system-reminder>`：照 CC 原樣進模型，終端顯示跳脫（不剝除）。
- meta 的 `source` 鍵**任何大小寫**都丟棄（比 CC 嚴，防冒充來源）。
- 回合後投遞也附不可信警語（比 CC 嚴，防注入）。
- 其餘照 CC：非字串 meta／content 整則丟棄（debug log）；capability 非物件視為連線失敗；`-p`／stream-json 不投遞；事件觸發 `UserPromptSubmit` hook；跳脫規則含全形與零寬變形，`</channel-x>` 不動。
- **安全偏離（lead 提出，PM 核准）：** 工具執行中到達的訊息不照 CC 在回合中以 `system` 角色插入，一律回合後送出（`user` 角色，附不可信警語）。理由：外部伺服器的內容不應取得 `system` 角色。

## 補測：非物件 capability、閒置 hook（sa 2027-01-01，`probe8`）

- `experimental["claude/channel"]` 為 `false`、`true`、`"yes"`、`0`、`null`、`[]`：**整個 MCP server 連線失敗**（`INVALID_RESULT`），不論是否列名（開發旗標列名與完全沒給旗標各測一次）。`{}` 連線成功；未列名時只記 `Channel notifications skipped: server srv not in --channels list for this session`。派工取的「全部失敗」與 CC 一致。
- **閒置**時的事件觸發 `UserPromptSubmit`，`prompt` 為整個 `<channel …>` 區塊。

