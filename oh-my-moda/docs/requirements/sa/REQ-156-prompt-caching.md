# 功能描述

為 ommd 的 Anthropic Messages API 出站請求預設加上 prompt caching（`cache_control` breakpoint），使 system prompt、tools 定義與對話前綴可被端點快取重用；提供 TTL 控制（5 分鐘／1 小時）、停用開關，以及 usage 回報鏈路（token 計數、`/usage`、statusline）。

背景：ommd 現況**完全沒有** cache_control 使用紀錄（2026-12-05 對 crates/ 以 `cache_control|cache_creation|prompt_cache` 檢索，零命中），且 REQ-155 OQ-1 已經 PM 裁決「另立 REQ 由 PM 單獨裁決」。本 REQ 即該 REQ。REQ-155 的 `--exclude-dynamic-system-prompt-sections` 只有在 caching 存在時才有實際成本效益，兩者應一併交付。

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/prompt-caching.md（How Claude Code uses prompt caching）

> TTL 分桶：
> - "**Main conversation**: your interactive turns, non-interactive `-p` runs, and Agent SDK turns, plus the helpers Claude Code runs inline with them" — subscription 且在 plan 額度內預設 **one hour**；usage credits／API key／cloud provider 預設 **five minutes**。
> - "**Everything else**: the requests Claude Code makes outside that conversation, such as subagents, workflows, in-process teammates, forks, compaction, and session titles" — 預設 **five minutes**。

> TTL 選擇順序（先匹配者勝）：
> 1. `FORCE_PROMPT_CACHING_5M=1`（兩桶皆強制 5 分鐘）
> 2. 該桶的 env var（`CLAUDE_CODE_PROMPT_CACHE_TTL` / `CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL`）
> 3. 該桶的 setting（`promptCacheTtl` / `subagentPromptCacheTtl`）
> 4. （僅 subagent 請求）subagent frontmatter 的 `cacheTtl`（v2.1.248+；subscription 走 usage credits 時被忽略）
> 5. `ENABLE_PROMPT_CACHING_1H=1`（兩桶皆 1 小時）
> 6. 該桶預設值
>
> "Each control takes `5m` or `1h`, and Claude Code ignores any other value."（四個設定/env 皆須 Claude Code v2.1.242+）

> Gateway 容錯：
> - "**Forwards them unchanged**: the block and your conversation cache the same as at the provider's own endpoint."
> - "**Rejects the marked request with a `400` error naming `cache_control`**: Claude Code re-sends the request with the marker moved off the block and onto your last conversation message, and keeps it there until Claude Code exits."
> - "**Removes the markers while returning success**: your entire conversation history bills as uncached input on every turn."

> 停用：`DISABLE_PROMPT_CACHING`、`DISABLE_PROMPT_CACHING_HAIKU`、`DISABLE_PROMPT_CACHING_SONNET`、`DISABLE_PROMPT_CACHING_OPUS`、`DISABLE_PROMPT_CACHING_FABLE`（後四者僅對該 alias 解析到的預設模型生效；`claude-sonnet-5` 這類 pinned model ID 不受 `DISABLE_PROMPT_CACHING_SONNET` 影響）。Haiku 一項涵蓋 main conversation 需 v2.1.283+。

> 用量可視化：
> - `/usage` 的 `Prompt cache (main)` 行（v2.1.251+）：命中率、misses、last miss 時間、expected rebuilds、warm/cold 與 TTL；likely-cause 文字 v2.1.260+。
> - statusline `prompt_cache.*`（REQ-076 已有欄位定義）。
> - `claude -p "hello" --output-format json` 的 `usage.cache_creation`：1 小時寫入記於 `ephemeral_1h_input_tokens`，5 分鐘寫入記於 `ephemeral_5m_input_tokens`。

> 另：對話中途追加的 system-context block 也會帶 cache marker（`DISABLE_EXPERIMENTAL_BETAS` 設 1 時不帶）。Tool search 啟用時 MCP tools 不佔前綴；cache 對 `@` 引用檔案、skill 注入等會失效（屬行為文件，非本 REQ 實作範圍的額外機制）。

另見 REQ-155 OQ-1（PM 裁決：另立本 REQ、單獨裁決）與 REQ-155-system-prompt-snapshot.md。

# 現況（ommd，2026-12-05 實測）
- crates 內無 `cache_control` / `ephemeral_` 任何命中；出站請求不含 cache breakpoint。
- REQ-031 的 usage JSON 無 `cache_creation_input_tokens` / `cache_read_input_tokens` 欄位。
- REQ-081（`/usage`）的「Prompt cache（main）」行因無資料源，唯一可呈現的降級態為「no prompt caching reported by the API」。
- REQ-076 statusline 規格列出 `prompt_cache.*` 欄位，但無資料可餵。

# 使用者故事
作為以 API 計費跑長會話的開發者，我希望未變動的前綴（system prompt、tools、歷史）不再每輪全價重算，使連續多輪的成本與延遲接近 CC 的行為；並且在端點或 gateway 不支援 cache 時不會報錯，只是回到無快取計費。

# 功能需求 (FR)

## A. 自動 breakpoint 注入
- FR-156-01：ommd 對送往 Anthropic 相容端點的每個請求，於 **system prompt 區塊** 與 **tools 定義區塊** 標記 `cache_control: {"type": "ephemeral"}`（ephemeral 為唯一型別）。對話中途追加的 system-context block（如 file-change notices）亦標記；設定 `DISABLE_EXPERIMENTAL_BETAS=1` 時該中途 block 不標記（對齊 CC）。
- FR-156-02：**前綴穩定性前提**。FR-156-01 有效的前提是 system prompt 與 tools 定義在會話內逐字節穩定；ommd 必須不引入會破壞前綴的變動（時間戳、隨機 id、每輪重排 tools）。違反時本 REQ 的效益歸零，AC-156-09 用來稽核。
- FR-156-03：compaction 後重建的前綴照常標記（不另設旗標）；subagent／fork／workflow fan-out 的請求各自建立自己的前綴，同樣標記。

## B. TTL 控制
- FR-156-04：預設分桶——main conversation（含 `-p` 與其 inline helpers）：可判定為 subscription 且在額度內 → `1h`，否則 `5m`；非 main（subagents、workflows、forks、compaction、session titles）：一律 `5m`。ommd 目前無 subscription 判定依據時（API key / 自建 gateway / 無法判定），main bucket 一律 `5m`（OQ-2）。
- FR-156-05：設定入口與優先序（先匹配者勝，數值僅接受 `5m`／`1h`，其他值忽略並 stderr 一次提示）：
  1. env `FORCE_PROMPT_CACHING_5M=1` → 兩桶皆 `5m`（覆寫一切，含 1h 強制）
  2. env `CLAUDE_CODE_PROMPT_CACHE_TTL`（main 桶）／`CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL`（other 桶）
  3. setting `promptCacheTtl` ／`subagentPromptCacheTtl`
  4. （僅 other 桶、僅 subagent 請求）subagent frontmatter `cacheTtl`；subscription 走 usage credits 時忽略（v2.1.248+ 語意）
  5. env `ENABLE_PROMPT_CACHING_1H=1` → 兩桶皆 `1h`
  6. FR-156-04 桶預設
- FR-156-06：兩個 setting 與四個 env 僅接受 `5m`／`1h`；其餘值靜默外的行為為「忽略該層並落入下一層」，啟動時 stderr 提示一次非法值。

## C. 停用與 kill switch
- FR-156-07：`DISABLE_PROMPT_CACHING=1`：所有請求不含任何 cache_control marker。
- FR-156-08：`DISABLE_PROMPT_CACHING_HAIKU`／`_SONNET`／`_OPUS`／`_FABLE`：僅當該 env=1 **且** 當次請求的主模型為該 alias（`haiku`／`sonnet`／`opus`／`fable`）解析出的預設模型時停用；pinned model ID（如 `claude-sonnet-5-5`）不受 alias 變數影響。要停掉 pinned model 用 `DISABLE_PROMPT_CACHING`。
- FR-156-09：以上環境變數在 `-p`／CI 環境同樣生效，不觸發互動提示。

## D. Gateway／相容端點容錯
- FR-156-10：若端點（或 LLM gateway）以 HTTP 400 拒絕請求且錯誤訊息指名 `cache_control`：ommd 將 marker 移至**最後一則 user message** 重送一次；成功後，本會話後續請求維持 marker 於該位置；失敗則放棄 marker（退回無 caching 計費），不得無限重試。
- FR-156-11：若端點靜默接受但剝除 marker（回應中 cache 用量欄位恆為 0／缺漏）：不視為錯誤、不重試進入 10；cache 統計如實顯示 0，不得顯示虛假命中率。
- FR-156-12：安全性——marker 僅為 `{"type":"ephemeral"}`，不得攜帶任何會話內容。

## E. 用量回報
- FR-156-13：stream-json（REQ-031）與 `--output-format json` 的 `usage` 物件必須含 `cache_creation_input_tokens`、`cache_read_input_tokens`，且 `cache_creation` 細分 `ephemeral_5m_input_tokens`／`ephemeral_1h_input_tokens`（欄位命名對齊 CC `claude -p --output-format json` 輸出）。端點未回傳時欄位缺省而非填 0（區分「未提供」與「零寫入」）。
- FR-156-14：REQ-081 `/usage` 的 Prompt cache（main）行改吃 FR-156-13 數據：hit ratio、misses、warm/cold 與 TTL；REQ-076 statusline `prompt_cache.*` 同源。端點不回傳 cache 欄位時，顯示 REQ-081 規定的 `no prompt caching reported by the API` 降級文案。
- FR-156-15：debug log（`--debug`，REQ-016/032）記錄每請求的桶別（main/other）、選定 TTL、marker 位置（system/tools/last-user-message/無）、FR-156-10 觸發事件。

# 非功能需求
- NFR-156-01：marker 注入不得改變請求語意；端點忽略 marker 時行為與無 caching 完全一致。
- NFR-156-02：breakpoint 注入為 O(1) 字串操作，不得引入額外網路往返或可感知延遲。
- NFR-156-03：向後相容——未設定任何新旗標時，行為＝啟用 caching（CC 預設）。若 moda 端點不支援，FR-156-10/11 必須兜住，不得硬失敗。
- NFR-156-04：停用旗標必須在「請求建構前」生效，不得需要重啟以外的特殊狀態。
- NFR-156-05：本 REQ 不得引入新的持久化敏感資料；marker 無內容，usage 統計沿用既有 session store。

# 驗收條件（可測試）
- AC-156-01：mock Anthropic 端點記錄請求 body——請求含 system block 與 tools 區塊，皆帶 `cache_control:{"type":"ephemeral"}`；同前綴第二輪請求，端點回 `cache_read_input_tokens > 0`，ommd 原樣轉發該欄位。
- AC-156-02：未設任何 env 時，API-key 模式下 usage 分解落入 `ephemeral_5m_input_tokens`；設 `CLAUDE_CODE_PROMPT_CACHE_TTL=1h` 後落入 `ephemeral_1h_input_tokens`；`subagentPromptCacheTtl: "1h"` 僅影響 subagent 桶。
- AC-156-03：`FORCE_PROMPT_CACHING_5M=1` + `CLAUDE_CODE_PROMPT_CACHE_TTL=1h` → 兩桶皆 5m。
- AC-156-04：`CLAUDE_CODE_PROMPT_CACHE_TTL=1d` → 忽略並回落桶預設（5m），stderr 提示非法值；`FORCE_PROMPT_CACHING_5M=0` 不觸發強制（非 `1` 視同未設）。
- AC-156-05：`DISABLE_PROMPT_CACHING=1` → 請求體不含任何 `cache_control`；`DISABLE_PROMPT_CACHING_SONNET=1` → `--model sonnet` 請求無 marker、pinned `claude-sonnet-5-5` 請求有 marker。
- AC-156-06：mock 回 400＋message 含 `cache_control` → ommd 重送且 marker 位於最後 user message；同會話第三輪請求 marker 仍在該處；debug log 有 FR-156-15 記錄。
- AC-156-07：mock 靜默剝除 marker（回應無 cache 欄位）→ 不報錯、不重試、`/usage` 顯示降級文案。
- AC-156-08：compaction 後（以小 context 預算觸發）下一請求前綴含重建後的 system prompt 且仍帶 marker；`/usage` 命中率可回升。
- AC-156-09：跨兩個 cwd 各跑 `-p "q"` 對同一 repo：前綴不同（符合 CC「目錄隔離」行為）；同目錄連跑兩次則前綴逐字節一致（隔離變因：REQ-155 的 exclude-dynamic 未啟用時 git status 行允許差異，啟用後必須一致）。
- AC-156-10：`--output-format json` 與 stream-json 皆含 FR-156-13 欄位；`/usage` Prompt cache 行顯示命中率與 warm/cold（REQ-081 FR-081-03 端對端樣本）。

# 開放問題（不自行裁決）
- OQ-1：**moda／LiteLLM 端點對 `cache_control` 的處理**——原樣轉送、400 拒絕、還是靜默剝除？若為三種之一以外的行為（例如整批請求失敗），FR-156-10 是否足夠？此項決定本 REQ 的實際收益，需 PM／基礎設施查證後裁決是否實作。
- OQ-2：ommd 是否存在可靠的「subscription（claude.ai OAuth）vs API key」判定？若無，FR-156-04 一律 5m（本 REQ 現行建議），訂閱用戶暫時拿不到 1h 預設。需實作時查證 moda 認證路徑。
- OQ-3：subagent frontmatter `cacheTtl`（v2.1.248+，實驗性）是否納入——建議與 REQ-006/014 一併評估，M3 後半。
- OQ-4：effort level 與 cache（CC 於 5.x 模型上 effort 變更不廢快取）——ommd 的 effort 實作（REQ-028/086）是否已滿足此性質，需實作時查證，若否另立缺陷。
- OQ-5：是否需要 `promptCacheTtl` 寫入 managed/組織層（ommd 無組織管理面，預設僅 user/project settings）——列為後續 REQ。

# 相依
- REQ-155-system-prompt-snapshot.md（前綴穩定性；OQ-1 之裁決來源）
- REQ-010-session-resume.md、REQ-009-context-compaction.md（compaction 後前綴重建）
- REQ-031-io-format.md（usage 輸出擴充）、REQ-076-statusline.md（`prompt_cache.*`）、REQ-081-usage-command.md（FR-081-03 資料源）
- REQ-013-model-selection.md／REQ-029-model.md（alias 解析）、REQ-006-subagents.md／REQ-014-custom-agents.md（other 桶）
- 來源：prompt-caching.md（2026-12-05 讀取）、cli-reference、settings-reference（`promptCacheTtl` 等列名）

# 建議里程碑
M3 — 依賴 REQ-155 落地與 OQ-1 端點查證；不阻塞 M2 權限模型主線。**未經 PM 單獨裁決（REQ-155 OQ-1 遺留）不得實作。**
