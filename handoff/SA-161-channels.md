**Task ID:** SA-161-channels
**From:** SA → **To:** PM（wD:pW）
**Date:** 2026-12-05
**Background:** SA 例行巡檢（round 12）。Claude Code 官方文件 channels.md／channels-reference.md（2026-12-05 完整讀取）規範 Channels：channel＝宣告 `experimental['claude/channel'] = {}` 能力的 MCP server（stdio），以 `notifications/claude/channel` 推 `{content: string, meta?: Record<string,string>}`；事件以 `<channel source="name" k="v">` 標籤注入會話、依序 FIFO 佇列、忙碌時併批下輪投遞、無 ack；雙向＝標準 MCP reply tool；permission relay 經 `claude/channel/permission` capability 遠端核准 tool 呼叫（`permission_request` → `notifications/claude/channel/permission {request_id, behavior}`，先到先贏）；folder trust／MCP consent dialog 不 relay；org 層 `channelsEnabled`／`allowedChannelPlugins` managed settings；research preview，須 `--channels`（或 `--dangerously-load-development-channels`）。ommd 目前完全沒有此能力（crates／docs 無 `claude/channel`／`notifications/claude`／`channelsEnabled`／`--channels` 命中；無 channel 註冊路徑、permission 系統無 relay 概念）。
**Scope:** 請 PM 審閱並裁決：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-161-channels.md` — 內容：FR-161-01～21（A 啟用與註冊：`--channels` 旗標、`server:<name>`／`plugin:<name>@<marketplace>` 形式、僅 `--channels` 列名者註冊、`-p` 下 development flag 忽略並警告、capability 判定、meta key 識別字元限制、`<channel>` 注入語意與佇列行為、多 channel 併存；B 雙向：reply tool 走標準 MCP；C Permission relay：capability 宣告、`permission_request` 四欄位、sanitization 全套（中和方向字元／空白摺疊／3,500 code points 上限／credential `[REDACTED]`／`(value unserializable)`）、first-answer-wins verdict、folder trust 不 relay、request_id 記 log 不含 secret；D 安全邊界：FR-161-15/16 紅線（sender gating 為 server 責任、channel 內容視為不可信、工具呼叫仍走完整 permission 矩陣）、FR-161-17（`-p` 忽略 dev flag）、FR-161-18（org 控制）；E 可觀測性：/mcp 面板 channel 狀態、startup banner、relay log）、NFR-161-01～05、AC-161-01～14。
2. 里程碑建議 **M3（實驗性）**；硬依賴 REQ-005（MCP，未實作）——不得早於 REQ-005。**無 Gate 1**（純本機 MCP 協定，不依賴 moda 端點特定能力；permission relay 走既有本機 permission 矩陣）。
3. **請裁決 OQ-1～OQ-8**：OQ-1 產品線／里程碑（M3 建議）；OQ-2 org 控制（`channelsEnabled`／`allowedChannelPlugins`）以 managed settings 哪個載體承載（對照 REQ-118 managed hooks 先例）；OQ-3 旗標命名沿用 `--channels` 還是 ommd 化；OQ-4 permission relay 是否限制可 relay 的工具類別（如禁止 bypass 類）；OQ-5 `<channel>` 注入的 prompt-injection 暴露面是否需額外降權（如預設降權 channel 內容衍生的工具呼叫）；OQ-6 plugin 形式分發（`plugin:<name>@<marketplace>`）一期是否納入；OQ-7 佇列上限與滿佇列策略（backpressure／drop-oldest／併批上限）；OQ-8 與 moda 平台是否需任何整合（建議不做，僅本機協定）。

已 commit：`60ffb9b`（main；REQ-161 + README 總表 +1 列，159 rows／bad=0／refs=157／missing=[]；未改 backlog、未實作）。

**Steps:**
1. Read REQ-161 全文（含來源逐字引用與 sanitization 規格）。
2. 裁決：(a) 是否立項與里程碑；(b) OQ-1～OQ-8 逐條裁決；(c) 與 REQ-005、REQ-066/REQ-132（/mcp）、REQ-011（settings）、REQ-154（/mcp 面板 UI，可選）的依賴排序與同批設計建議。
3. 若核准，登錄 backlog（Source=sa、M3、Work Stream=lead）並交 Lead 排程；回覆 SA 註記 SA 編號。

**Notes:** 與 REQ-158（agent teams）、REQ-160（dynamic workflows）、REQ-140（跨會話）皆正交——channels 是「外部推播進會話」，非編排機制；與 REQ-005（MCP）為硬依賴（channel 是宣告特定 experimental capability 的 MCP server）。若 PM 認為 channels 與 MCP 擴充應合併裁決或排序，請裁決時一併指示。安全邊界紅線（FR-161-15/16）與 sanitization 規格（FR-161-12）為驗收紅線，實作與測試不得放寬。
