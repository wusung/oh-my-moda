# 功能描述

為 ommd 引入 **Channels**：外部 MCP server 經 stdio 將 `notifications/claude/channel` 事件推入執行中會話，使 Claude 能於使用者離開時即時反應（CI 失敗、監控告警、聊天訊息）。Channel 可為單向（僅推播）或雙向（chat bridge，以 reply tool 回傳）；宣告 permission capability 的 channel 可將 tool 核准請求轉送遠端，由遠端回覆 verdict。對標 Claude Code channels（research preview）。

背景：channels 是 MCP 協定之上的一層薄約定（experimental capability `claude/channel`），不依賴模型端點——moda／任一 OpenAI 相容端點皆適用，ommd 現無此能力；README 總表無 channels 列（2026-12-05 grep 確認）。與既有 MCP（REQ-005，工具被動呼叫）、跨會話訊息（REQ-140，ommd↔ommd）、排程（REQ-088/090）不同：channels 是**外部系統主動推入當前會話**的入站路徑。與 REQ-158（agent teams）、REQ-160（workflows）正交。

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
- FR-161-01：新增 `--channels <spec>...`（可重複；空白分隔，例：`--channels server:webhook plugin:fakechat@claude-plugins-official`）。`server:<name>` = 以 MCP 設定中的 server 名稱註冊；`plugin:<name>@<marketplace>` = 經 plugin 系統取得的 channel（plugin 系統成熟度見 OQ-6；一期至少交付 `server:`）。
- FR-161-02：僅 `--channels` 明列的 server 註冊 channel listener；`.mcp.json` 存在不足以啟用（照抄 CC）。startup 顯示 channels 通知行（已註冊清單）；未註冊者若宣告了 channel capability，顯示原因（未列入 `--channels`）。
- FR-161-03：`--dangerously-load-development-channels <spec>...`（命名見 OQ-3）：bypass allowlist，僅限本地互動開發；**在 `-p`／SDK 模式下被忽略並警告**（照抄 CC）。
- FR-161-04：channel 判定＝MCP server 於 `initialize` 回應中宣告 `capabilities.experimental["claude/channel"] = {}` 才註冊；未宣告者其工具照常可用、無任何 channel 行為。org 政策阻擋時顯示原因且不註冊（照抄 CC 行為：server 照常連線、工具可用、事件不投遞）。
- FR-161-05：`notifications/claude/channel` 處理：params `{content: string, meta?: Record<string,string>}`；`meta` key 僅收 [A-Za-z0-9_]，其餘靜默丟棄；`meta` 各成對值成為 `<channel>` tag 屬性（插入順序＝物件序）；`source` 屬性由 ommd 依 server 名稱自動填入。body 原樣進入 `<channel source="…" …>…</channel>` 標籤。
- FR-161-06：注入語意：channel 事件作為 user-role 訊息注入會話，標籤為內容前綴；事件入佇列依序處理；會話忙碌時併批至下一 turn。ommd 不回覆 MCP notification ack（協定無 ack）；送達確認由 channel server 自行以 reply tool 實作。事件在插入前不得截斷或改寫 `content`（除 tag 屬性轉義外）。
- FR-161-07：注入的 `<channel>` 標籤對模型呈現為單一訊息區塊；`instructions` 欄位（server 提供）於連線時注入為 context（與 CC 一致），用於教模型如何處理事件與何時呼叫 reply tool。
- FR-161-08：多 channel 併存：`--channels a b` 多個；事件匯入同一佇列，以 `source` 屬性區分；不設跨 channel 的順序保證（單一 server 內有序即足夠）。

## B. 雙向與 reply tool
- FR-161-09：雙向＝標準 MCP 機制：server 宣告 `capabilities.tools={}` 並實作 tools（如 `reply`）；ommd 照一般 MCP tools 處理（REQ-005），不設 channel 專屬 tool 路徑。permission 提示等同其他 MCP tool。

## C. Permission relay
- FR-161-10：若 server 宣告 `capabilities.experimental["claude/channel/permission"] = {}`（物件；`false` 或缺省＝不接收 relay），且該 server 已以 `--channels` 啟用、本會話有 terminal 權限提示開啟：ommd 額外送出 `notifications/claude/channel/permission_request`，params 四欄位：`request_id`（5 字母，小寫 a–z 去 l、隨機）、`tool_name`、`description`、`input_preview`。
- FR-161-11：`description`／`input_preview` 送出前淨化（對齊 CC v2.1.211／v2.1.234）：(a) 中和 directional override、不可見字元、引號／角括號形似字元；(b) 空白 run 摺疊為單一空格；(c) 每值上限 3,500 code points，超出保留頭尾並插入 `⋯ N code points elided ⋯`；`input_preview` 對每個 top-level 欄位分別套用，並保留 JSON 結構引號；(d) 疑似 provider credential（API key／PAT 樣式）遮罩為 `[REDACTED]`，key 名一併遮罩；含 shell 語法／路徑／URL 字元的 span 不遮罩；無法辨識前綴或含空白者不遮罩；(e) 無法安全序列化的 top-level 值以 `(value unserializable)` 取代（其餘欄位不受影響）。
- FR-161-12：入站 verdict：`notifications/claude/channel/permission`，`{request_id, behavior:"allow"|"deny"}`。僅 request_id 命中未結案請求時生效；否則靜默丟棄。本地 terminal 與遠端 verdict 同答先到先贏，另一方關閉。verdict 僅影響該次呼叫，不影響後續。
- FR-161-13：relay 範圍：僅 tool-use 審批（Bash／Write／Edit 等）；**folder trust 與 MCP server consent 對話框不 relay**（照抄 CC）。僅已 opt-in（`--channels`）且宣告 capability 的 server 收得到 permission_request（v2.1.234+ 語意）。
- FR-161-14：relay 送出同時本地 dialog 保持開啟；遠端與本地皆可應答；遠端應答後本地 dialog 關閉並記錄（log 含 request_id 與來源 channel）。

## D. 安全邊界
- FR-161-15（紅線）：文件明示：channel server 的 sender gating 是 server 端責任（依 sender identity 而非 room/chat id；pairing 為官方建議 bootstrap）；未 gating 的 channel＝prompt injection 向量；ommd 文件須含此警示與建議設定。ommd client 不嘗試驗證遠端 sender。
- FR-161-16（紅線）：`<channel>` 注入內容一律視為不可信輸入；工具呼叫仍走完整 permission 流程（permission mode × allow/deny/ask 矩陣）；bypassPermissions 下 channel 事件可觸發任意工具——文件明示風險。`-p` 下需終端互動的工具（AskUserQuestion、plan mode 核准等）不可用，行為與既有 `-p` 語意一致。
- FR-161-17：`--dangerously-load-development-channels` 在 `-p`／SDK 模式忽略並警告（照抄 CC）。
- FR-161-18：組織層控制（若 ommd 有 managed/enterprise settings 載體，見 OQ-2）：`channelsEnabled`（總開關；關閉時所有 channel 不註冊、事件不投遞、startup 警告）與 `allowedChannelPlugins`（允許清單，取代預設）。

## E. 可觀測性與診斷
- FR-161-19：`/mcp` 面板 channel server 顯示 channel 狀態（connected/failed；failed 時附 stderr 尾行）；`/debug` 或等效模式輸出 channel 註冊紀錄（照抄 CC `--debug` 行為）。
- FR-161-20：startup banner／通知行列出已註冊 channels；因 allowlist／org 政策未註冊者顯示原因（照抄 CC 語意）。
- FR-161-21：permission relay 的 request／verdict 寫入 session log（含 request_id、tool_name、behavior、來源 channel；**不含** input_preview 原文中的 secret——沿用 FR-161-11 遮罩結果）。

# 非功能需求 (NFR)

- NFR-161-01：channel server 為獨立進程（MCP stdio）；ommd 不內嵌任何 chat SDK、不新增外部 runtime 依賴；任何語言實作的 MCP channel server 皆可用。
- NFR-161-02：每個 channel 事件的處理不得阻塞輸入迴圈；佇列滿時的行為須明確（建議：丟棄最舊並記錄，或拒收並 log——列 OQ-7）。
- NFR-161-03：permission relay 的 request_id 空間 ≥ 26^5、碰撞時拒絕重複發出（同 id 不得同時兩個未結案請求；重複 id 的 verdict 一律丟棄——照抄 CC 語意）。
- NFR-161-04：注入 `<channel>` 內容中的 `<`／`>` 字元不做 HTML 逸脫（保持原文），但 tag 結構由 ommd 產生、body 不得被解析為 ommd 內部控制序列；文件載明 content 為 untrusted data。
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
- AC-161-10：`-p` 模式下 `--dangerously-load-development-channels` 被忽略且 stderr 警告；`--channels` 仍可收事件（不需互動核准的工具自動執行；需核准者依 -p 語意不可用）。
- AC-161-11：org 政策（若實作 FR-161-18）：`channelsEnabled=false` → 全部 channel 不註冊＋startup 警告；`allowedChannelPlugins` 不含某 plugin → 該 plugin 不註冊、其餘可用。
- AC-161-12：惡意 content（含 `</channel>` 字串、巨量 meta、非識別字元 meta key）→ 標籤結構不破壞、非識別 meta key 被丟棄、無崩潰、無注入 ommd 控制序列。
- AC-161-13：`/mcp` 面板顯示 channel server 為 connected；kill server → 面板顯示 failed 並附 stderr 尾行；事件不再投遞。
- AC-161-14：permission relay log（FR-161-21）含 request_id/tool_name/behavior，且不含未遮罩 secret。

# 開放問題

- OQ-1（產品線／里程碑）：是否納入 ommd 產品線？建議 M3 實驗性（對標 CC research preview）；不納入則關閉本案。
- OQ-2（org 控制）：ommd 是否有 managed/enterprise settings 載體實作 `channelsEnabled`／`allowedChannelPlugins`？若無，一期預設為「`--channels` 即允許（session 級 opt-in）」是否可接受？（參照 REQ-118 managed hooks 之載體現況。）
- OQ-3（旗標命名）：`--dangerously-load-development-channels` 沿用 CC 名稱，或 ommd 化（如 `--dangerously-load-dev-channels`）？ommd 原則上對齊 CC 命名，除非 moda 平台有衝突。
- OQ-4（relay 權限面）：遠端 verdict 是否僅限特定工具類別？是否允許 relay 批准高風險操作（如 `Bash(rm …)`）？建議：照抄 CC（不分類，僅靠 sender allowlist＋文件警示），或加一組 `channelRelayAllowTools` 限制——請 PM 裁決。
- OQ-5（注入呈現）：`<channel>` 事件以 user role 注入是否可接受的 prompt-injection 暴露面？是否需要 ommd 額外的 per-event 信任標記／權限降級（例：channel 事件觸發的 turn 禁止 bypassPermissions 提升）？請 PM 裁決（安全紅線級）。
- OQ-6（plugin 分發）：一期是否支援 `plugin:<name>@<marketplace>` 形式（依賴 ommd plugin 系統成熟度），或僅 `server:<name>`（直接 MCP 設定）？建議一期僅 `server:`，plugin 形式列二期。
- OQ-7（佇列策略與上限）：事件佇列上限與滿佇列行為（丟最舊 vs 拒收）；session 關閉時未處理事件如何處置（丟棄＋log vs 提示）。
- OQ-8（moda 關係）：ommd channel 與 moda 平台是否需任何整合（例：由 moda 管控允許的 channel 清單）？建議不做（channel 為本機功能），請 PM 確認。

# 依賴

- REQ-005（MCP 基礎：stdio transport、capability 協商、tools 發現）— 硬依賴。
- REQ-006/權限系統（permission mode × allow/deny/ask 矩陣、bypassPermissions）— relay 的本地落點。
- REQ-066（`/mcp` 子命令）、REQ-132（`/mcp` 面板 Server message 列）— 狀態顯示。
- REQ-011（settings：`channelsEnabled`／`allowedChannelPlugins` 若 PM 裁決納入）。
- REQ-154（渲染層，若 permission relay 需專用 UI；否則沿用既有 permission prompt）。
- 與 REQ-140（跨會話訊息）、REQ-158/REQ-160 正交。

# 里程碑

**M3（實驗性建議）**。無 Gate 1 端點未知數（不依賴 Anthropic 認證；純 MCP 本機協定）。排程不得早於 REQ-005（MCP）落地；建議與 MCP 基礎設施同批或之後。PM 裁決前不派工。
