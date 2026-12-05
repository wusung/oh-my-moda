# 功能描述

為 ommd 增加 advisor tool：讓主模型在任務執行中的關鍵時刻（承諾做法前、反覆失敗時、宣告完成前）向一個較強（或同級）的 advisor 模型請求一次性指引；advisor 於 Anthropic 基礎設施上以 server tool 執行，接收完整對話（含全部 tool call 與結果），回傳指引後主模型繼續。啟用方式三種：`/advisor` 命令、`advisorModel` 設定、`--advisor` 旗標。

背景：Claude Code 已具備此能力（官方文件 advisor.md）；ommd 目前**完全沒有** advisor 相關實作（2026-12-05 對 crates/ 與 docs/requirements/sa/ 檢索：`advisor` 僅出現於 REQ-126（`/advisor` 參數 Tab 補全，明文註記「ommd 尚無 `/advisor` 命令，此三命令之補全隨命令落地驗收」）與本 REQ）。

**本 REQ 為實驗性功能對齊（對齊 Claude Code 為目標），且其端點可行性與 REQ-156（SA-156）同屬 moda/LiteLLM→MODA 路徑的未知數，列為 OQ-1 與實作門檻；PM 裁決前不得實作。**

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/advisor.md（Escalate hard decisions with the advisor tool）

> "The advisor tool is experimental and requires the Anthropic API, Claude Platform on AWS, or Claude Models on Google Cloud (Anthropic managed). On Claude Platform on AWS or Claude Models on Google Cloud (Anthropic managed), it requires Claude Code v2.1.300 or later. It isn't available on Amazon Bedrock, Google Cloud's Agent Platform, or Microsoft Foundry. Behavior, pricing, and availability may change."

> "The advisor tool lets Claude consult a second, typically stronger model at key moments during a task, such as before committing to an approach, when stuck on a recurring error, or before declaring a task complete. The advisor receives the full conversation, including every tool call and result, and returns guidance that Claude applies before continuing."

> "The advisor runs server-side on Anthropic's infrastructure as a [server tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/advisor-tool), available to both subscription and API-billed accounts. You choose which model acts as the advisor, and Claude decides when to call it."

啟用方式（三擇一，皆啟用 advisor）：

> "**`/advisor` command**: set or change the advisor mid-session and save it as your default
> **`advisorModel` setting**: configure a persistent default in your settings file
> **`--advisor` flag**: set the advisor for a single session at launch"

> "After the session starts, Claude Code shows an `Advisor Tool (experimental) is on and may use more tokens · /advisor` notification."

`/advisor` 命令語意：

> "Run `/advisor` without arguments to open a picker listing the available advisor models, or pass the model directly: `/advisor opus`. The command confirms with `Advisor set to` followed by the advisor model name. Your selection is saved to `advisorModel` in your user settings and persists across sessions, except in the cases the `advisorModel` entry lists as applying to the current session only."

> "The command also works where there is no terminal picker: in non-interactive mode with `-p`, in the Agent SDK, in the desktop app, and over Remote Control. This requires Claude Code v2.1.260 or later. On those surfaces:
> - Run `/advisor` with no argument to print the current advisor model and the aliases it accepts.
> - Run `/advisor` with a model, such as `/advisor opus`, to set it.
> - Run `/advisor off` to turn it off."

> "Claude Code doesn't invoke a saved advisor that an `availableModels` allowlist in your settings excludes. To use the advisor, pick an allowed model with `/advisor`."
> "Claude Code still saves an advisor that your current main model doesn't support. That advisor activates after you switch to a compatible main model with `/model`. If the API already refused the saved advisor in the current conversation, it stays off until `/clear` or `/compact`, even after you switch models."

`advisorModel` setting：

> "To configure the advisor as a default without opening a session, set it in your settings file: `{ \"advisorModel\": \"opus\" }`"

`--advisor` 旗標：

> "Claude Code uses the flag instead of the `advisorModel` setting for that session. It doesn't list `--advisor` in `claude --help`. Claude Code exits with an error at launch if:
> - The session's main model doesn't support the advisor
> - The requested model, such as Haiku 4.5, can't act as an advisor
> - An `availableModels` allowlist excludes the requested model
> - You requested Fable and your account still requires the usage-credits consent
>
> If you start a background session with `--advisor` and one of these applies, Claude Code starts the session without the advisor instead of exiting.
>
> If the model you pass can act as an advisor but ranks below your main model, the session starts whether or not it's a background session. Your main model then runs without the advisor."

模型配對（advisor 必須 rank ≥ 主模型；表列為 CC 原始順序，低→高）：

| Main model | Accepted advisors |
|---|---|
| Haiku 4.5 | Fable, Opus, Sonnet, Haiku 5.5 |
| Sonnet 4.6 | Fable, Opus, Sonnet, Haiku 5.5 |
| Opus 4.6 | Fable, Opus, Sonnet 5 or later, Haiku 5.5 |
| Sonnet 5 or Haiku 5.5 | Fable, Opus 4.7 or later, Sonnet 5 or later, Haiku 5.5 |
| Opus 4.7 or Opus 4.8 | Fable, Opus 4.7 or later, Sonnet 5.5 |
| Sonnet 5.5 | Fable, Opus 5 or later, Sonnet 5.5 |
| Opus 5 or Opus 5.5 | Fable, Opus 5 or later |
| Fable 5 | Fable 5.2, Fable 5.1, or Fable 5 |
| Fable 5.1 | Fable 5.2 or Fable 5.1 |
| Fable 5.2 | Fable 5.2 |

> "Fable 5.2 requires Claude Code v2.1.321 or later, and Fable 5.1 requires v2.1.257 or later. Fable models require Fable access. Sonnet 5.5 as the advisor for an Opus 4.7 or Opus 4.8 main model requires Claude Code v2.1.287 or later. Haiku 5.5 as the main model or as the advisor requires Claude Code v2.1.293 or later."

> "Set the advisor as `fable`, `opus`, or `sonnet`. These aliases resolve to Claude Code's built-in default version for each model family, which advances with new Claude Code releases. You can also pass a full model ID such as `claude-opus-5-5` or `claude-haiku-5-5`. Haiku 4.5 can call the advisor but can't act as one."

> "Subagents inherit the configured advisor and apply the same pairing check against their own model."
> "Claude Code validates the pairing before sending a request, and the API validates it again:
> - For an advisor that ranks below the main model, Claude Code doesn't attach it to the main model's requests. The `/advisor` command output and a notification show this; ... Subagents whose own model satisfies the pairing may still use the advisor.
> - If the API refuses the pairing of an advisor that Claude Code attached, Claude Code resends that request without the advisor. The conversation continues without one, so you see no error and get no advisor calls. If you then pick a different advisor with `/advisor`, it takes effect after `/clear` or `/compact` and in new sessions.
> - If the main model or the advisor is a model Claude Code does not recognize, the advisor is not attached."

Fable advisor 與 usage credits：

> "If your account requires the consent to bill Fable usage to usage credits, accept it before you use Fable as the advisor. Before you have accepted it, Claude Code doesn't save Fable as the advisor when you type `/advisor fable` or pick Fable in the `/advisor` picker. The picker points you to `/model fable` instead. With Fable already saved as your `advisorModel`, Claude Code sends requests without the advisor."

觸發時機：

> "Claude decides when to call the advisor. It tends to consult before committing to an approach, when an error keeps recurring, and before declaring a task done, but the timing is model-driven rather than rule-based. You can ask for a consultation in your prompt the same way you would request any tool, for example `consult the advisor before you continue`. There is no setting to cap or force advisor calls; if you want Claude to consult more or less often during a task, say so in your instructions."

呈現：

> "When Claude calls the advisor, the transcript shows an `Advising` line with the advisor model name while the call is in progress. When the result returns, the line reports whether the advisor gave guidance:
> - **Reviewed**: the line confirms that the advisor has reviewed the conversation. When the advisor returned readable guidance, press `Ctrl+O` to read it.
> - **Declined**: the line reads `Advisor declined to advise on this request`. If the advisor gave a reason, press `Ctrl+O` to read it.
> - **Unavailable**: the advisor call failed, and the line reads `Advisor unavailable (<error_code>)`, where `<error_code>` is the code the call returned."
> "The advisor always receives the full conversation, and Claude controls the timing."
> "Claude generally follows the advisor's guidance, but adapts when its own evidence contradicts a specific claim…"

成本：

> "When Claude calls the advisor, the advisor model reads the conversation, so each call consumes tokens at the advisor model's rates in addition to your main model's usage. …
> - **API billing**: you pay the advisor model's input and output rates for advisor tokens
> - **Subscription plans**: advisor usage counts toward your plan's usage limits, except that a Fable advisor bills to usage credits on plans where Fable usage does"
> "Advisor usage counts toward the session totals shown by `/usage`."

對 prompt caching 的影響：

> "Enabling or disabling the advisor mid-session does not invalidate your main model's prompt cache. Unlike switching models, toggling `/advisor` keeps the cached prefix intact, and the advisor's returned guidance is cached as part of the transcript on later turns."
> "The advisor model's own read of the conversation is not cached. Each advisor call processes the full transcript anew, with no reuse between calls."

Requirements：

> "* **Provider**: the Anthropic API, Claude Platform on AWS, or Claude Models on Google Cloud (Anthropic managed), not Amazon Bedrock, Google Cloud's Agent Platform, or Microsoft Foundry. On Claude Platform on AWS or Claude Models on Google Cloud (Anthropic managed), the advisor requires Claude Code v2.1.300 or later.
> * **LLM gateway**: through an LLM gateway configured with `ANTHROPIC_BASE_URL`, availability depends on whether the gateway forwards the request intact to the Anthropic API. If the gateway or its upstream doesn't recognize the advisor tool, see Automatic retry and error forwarding for how Claude Code responds.
> * **Supported main model**: Fable, Opus 4.6 or later, Sonnet 4.6 or later, Haiku 4.5, or Haiku 5.5.
> * **Feature-flag fetching**: unless you're on Claude Platform on AWS or Claude Models on Google Cloud (Anthropic managed), the advisor needs a feature flag fetched from Anthropic. A session with a variable that turns fetching off, such as `DISABLE_TELEMETRY`, doesn't have that flag."

停用：

> "To stop using the advisor, run `/advisor off` or choose **No advisor** in the `/advisor` picker …
> To disable the advisor tool entirely, set `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`. The `/advisor` command becomes unavailable and any configured `advisorModel` is ignored. The `--advisor` flag is accepted but has no effect."

# 現況（ommd，2026-12-05 實測）

- `grep -ri advisor` 於 crates/ 與 docs/requirements/sa/：`/advisor` 僅見於 REQ-126（參數 Tab 補全；明文「ommd 目前無 `/advisor` 命令，此三命令的補全隨命令落地驗收」）。無任何 advisor tool 實作、無 `advisorModel` 設定鍵、無 `--advisor` 旗標、無 `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` 處理。
- ommd 無 feature-flag 通道（無 Anthropic feature flag fetch 機制）；`DISABLE_TELEMETRY` 類變數僅影響遙測（REQ-065/120 範圍），不具備 "flag 未取得 → advisor 不可用" 語意。
- 出站端點為 moda（LiteLLM proxy，127.0.0.1:4000）→ MODA OpenAI `/v1/chat/completions`（T-019 已證實 moda 無 `/v1/messages`）。advisor 是 Anthropic server tool；moda 是否轉送該 tool 至後端、後端是否支援、錯誤如何呈現，**目前無任何證據**（與 SA-156 Gate 1 同型問題）。
- ommd 模型目錄（`/model`）為 moda 模型名，與 CC 的 `fable`/`opus`/`sonnet` alias 與 pairing 表無既有對應關係。
- ommd 無 subscription / usage-credits 判定（SA-156 OQ-2 已裁決：不實作該判定）。

# 使用者故事

作為以 ommd 跑長任務（大型重構、反覆除錯、完成前覆核）的開發者，我希望在關鍵決策點讓較強模型審視同一份對話並給出指引，而不必整場切換主模型；且當端點不支援時，行為為明確降級而非報錯或假成功。

# 功能需求 (FR)

## A. 啟用面

- FR-157-01：三種啟用方式語意對齊 CC（逐字見來源節）：(1) `/advisor [<model>|off]` — 無參數於互動模式開啟 picker；於 `-p`／SDK 等無 picker 表面（ommd 對應：非互動模式）列印目前 advisor 與其接受的 alias 清單（v2.1.260 語意）；帶參數設定並確認 `Advisor set to <model>`；`off` 關閉。(2) `advisorModel` 使用者設定鍵（JSON 字串，如 `"opus"`），跨會話持久化，例外為 CC settings-reference `advisorModel` 條目列舉之「僅本會話」情形。(3) `--advisor <model>` 啟動旗標，覆寫 `advisorModel`（僅本會話），**不列入 `--help`**。
- FR-157-02：會話啟動且 advisor 生效時，顯示 `Advisor Tool (experimental) is on and may use more tokens · /advisor` 通知（一次）。
- FR-157-03：`--advisor` 於啟動時硬錯誤退出（互動與 `-p` 前景）的四種情形（原文）：主模型不支援 advisor；指定模型不能作為 advisor（如 Haiku 4.5）；`availableModels` 不含指定模型；Fable 且未同意 usage credits。背景會話（ommd 對應：背景任務/detached 會話，若有）遇上述情形改為**不帶 advisor 啟動**，不得退出。
- FR-157-04：`--advisor` 指定的模型可當 advisor 但 rank 低於主模型時，會話正常啟動、advisor 不掛載；`/advisor` 輸出與一則通知須顯示此狀態。

## B. 配對與驗證

- FR-157-05：內建配對表（本 REQ §來源 逐字表）作為 rank 依據；advisor 必須 rank ≥ 主模型。表外模型：官方未列出者視為「不識別」，不掛載（FR-157-09）。
- FR-157-06：alias `fable`／`opus`／`sonnet` 解析至內建預設版本（隨 ommd 版本演進）；亦接受完整模型 ID。版本門檻（CC 原文，供實作對照）：Fable 5.2 → CC v2.1.321+；Fable 5.1 → v2.1.257+；Opus 4.7/4.8 以 Sonnet 5.5 為 advisor → v2.1.287+；Haiku 5.5（主或 advisor）→ v2.1.293+。ommd 之對應版本閘門待 OQ-2／OQ-4 裁決後定。
- FR-157-07：Haiku 4.5 可作主模型並呼叫 advisor，但不可作 advisor。
- FR-157-08：兩層驗證——(1) 送出前本地檢查配對，不滿足即不掛載；(2) API 拒絕已掛載之配對時，去掉 advisor 重送該請求一次，會話繼續、無錯誤中斷；使用者隨後改選 advisor 於 `/clear` 或 `/compact` 後及新會話生效。
- FR-157-09：主模型或 advisor 為 ommd 不識別之模型 → 不掛載（靜默降級＋通知，不得報錯）。
- FR-157-10：`availableModels` 排除之 advisor 不被叫用；主模型切換至相容模型後，先前儲存但未掛載之 advisor 自動生效（除非該會話中 API 已拒過——則維持停用至 `/clear`/`/compact`）。
- FR-157-11：subagent（ommd 對應 REQ-035/REQ-084 之子代理機制）繼承已設定的 advisor，並以各自模型重新執行配對檢查。
- FR-157-12：Fable advisor 與 usage credits：未取得同意前，`/advisor fable` 不寫入設定、picker 指向 `/model fable`；已存 `advisorModel: "fable"` 且無同意 → 請求不附 advisor。ommd 無 usage-credits 概念，落地方式見 OQ-4。

## C. 運作與呈現

- FR-157-13：觸發時機由模型決定（非規則式、無上限、無法強制）；使用者可於 prompt 中明示（如 `consult the advisor before you continue`）。
- FR-157-14：叫用時 transcript 顯示 `Advising` 行（含 advisor 模型名）；完成後行內結果分三態：`Reviewed`（可讀全文，CC 為 Ctrl+O；ommd 依自身快捷鍵體系對應）、`Declined`（`Advisor declined to advise on this request`）、`Unavailable`（`Advisor unavailable (<error_code>)`，`<error_code>` 為該次呼叫回傳之錯誤碼）。
- FR-157-15：advisor 一律接收完整對話（含全部 tool call 與結果）；ommd 不得截斷或摘要後轉交（無其他鏡頭可見性選項）。
- FR-157-16：主模型一般採納 advisor 指引，但證據矛盾時得調整並揭露衝突（行為基準，寫入測試的可觀察面：衝突時主模型須說明，而非靜默照做或靜默忽略）。

## D. 計費與用量

- FR-157-17：advisor token 計入 `/usage` 會話總量（REQ-081 接線）；ommd 端若端點未回傳 advisor 用量欄位，顯示「not reported」而非 0 或捏造值（對齊 REQ-031/REQ-081 缺省≠0 原則）。
- FR-157-18：會話中途切換 advisor（開/關/改選）**不得**使主模型 prompt cache 失效（對齊 REQ-156）；advisor 自身之讀取不快取，每次呼叫重新讀全對話。

## E. 停用與相容

- FR-157-19：`CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`：`/advisor` 命令不可用；`advisorModel` 被忽略；`--advisor` 接受但無效。
- FR-157-20：`/advisor off`（或 picker「No advisor」）關閉 advisor；其與 `advisorModel` 持久化之互動（是否清除已存值）CC 文件未定義 → OQ-6，實作前須裁決。
- FR-157-21：端點不支援 advisor tool（例如閘道不認識該 server tool）時，比照 REQ-156 FR-156-10/11 之容錯精神：不得無限重試、不得假裝 advisor 有回答、不得讓主回合失敗；降級為無 advisor 繼續，並於 transcript 呈現 `Unavailable` 態；是否重試一次由 FR-157-08(2) 之「API 拒絕已掛載配對」路徑處理。
- FR-157-22：ommd 無 Anthropic feature-flag 通道；不得以「flag 未取得」為由靜默停用——可用性判定改由「端點是否接受 advisor tool」實測決定（同 SA-156 Gate 1 模式），並以 debug log 記錄（對齊 REQ-156 FR-156-15 精神）。

# 非功能需求 (NFR)

- NFR-157-01：advisor 不生效時（未啟用／被 env 停用／配對不成立），主模型請求路徑零額外延遲、零額外 token。
- NFR-157-02：advisor 失敗不得使主回合失敗（FR-157-08/21 為實作保證）。
- NFR-157-03：資料流須明文：advisor 收到完整對話＝對話內容（含工具輸出）送往 advisor 模型端點；docs 須揭露此資料流；不得超出對話範圍送檔案系統內容。
- NFR-157-04：實驗性標記：所有面向使用者的字串（啟動通知、文件）標明 experimental；CC 行為變更時 ommd 以對齊 CC 為優先。
- NFR-157-05：不新增持久化敏感資料；`advisorModel` 為一般設定，不含機敏內容。

# 驗收條件（可測試）

- AC-157-01：設定 `advisorModel: "opus"` 啟動，主模型為 Sonnet 系，啟動顯示實驗性通知；`/advisor`（無參數，非互動模式）輸出目前 advisor 與 alias 清單。
- AC-157-02：`--advisor opus` 單次啟動覆蓋 `advisorModel: "sonnet"`；該會話結束後 settings 中仍為 `sonnet`。
- AC-157-03：主模型 Fable 5.2 + `--advisor sonnet` → 啟動不掛載 advisor（rank 不足），會話正常、`/advisor` 顯示未掛載狀態；Fable 5.2 + `--advisor fable` → 掛載。
- AC-157-04：`availableModels: ["opus"]` 且 `advisorModel: "sonnet"` → 前述配對不生效；改選 opus 後生效。
- AC-157-05：`CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` 下：`/advisor` 不可用、`advisorModel` 忽略、`--advisor opus` 無效果且會話正常。
- AC-157-06：API 拒絕已掛載配對（mock 端點回 400 named pairing）→ 請求去掉 advisor 重送一次、會話繼續、無使用者可見錯誤；再次 `/advisor <其他>` 於 `/clear` 後生效。
- AC-157-07：端點回傳不可識別 advisor tool（mock 400/strip）→ transcript 顯示 `Advisor unavailable (<code>)`；主回合正常完成；無重試風暴（請求次數 = 2：原請求＋去 advisor 重送，或依 FR-157-21 裁決後之次數）。
- AC-157-08：advisor 呼叫發生時 transcript 顯示 `Advising` 行；結果態三態（Reviewed/Declined/Unavailable）皆有對應輸出快照測試。
- AC-157-09：切換 advisor 前後，主模型 prompt cache 命中不受影響（以 REQ-156 debug log / usage cache_read 驗證；無 REQ-156 時以請求前綴位元組比對驗證）。
- AC-157-10：Haiku 4.5 作 advisor → `--advisor haiku`（alias 解析後）啟動硬錯誤退出（互動）；Haiku 4.5 作主模型正常掛載 advisor。
- AC-157-11：subagent 以 Sonnet 執行、主會話 Opus → subagent 套用相同 pairing 規則驗證自身模型（可掛載 Sonnet 級 advisor）；主會話 pairing 不受 subagent 影響。
- AC-157-12：未取得端點 advisor 支援證據前（OQ-1 未解除），功能預設關閉且 `/advisor` 不出現於 `--help`；文件明示 experimental 與端點依賴。

# 開放問題

- **OQ-1（Gate 級，阻塞實作）**：moda（LiteLLM → MODA OpenAI chat/completions）對 Anthropic advisor server tool 的轉送行為——轉送並後端執行？後端不支援（400/剝除/忽略）？與 SA-156 Gate 1 同型，需 platform 以最小探針實測並由 PM 裁決（可比照 SA-156 (b) 節格式：proxy log／config 鍵名（不得含金鑰）／最小請求實測／MODA 後端能力，無法判定時照實回報）。**未裁決前不得實作、不得排入整合。**
- OQ-2：alias（fable/opus/sonnet）與 moda 模型目錄的對應。moda 無 CC 的 built-in default version 概念；ommd 的「內建預設版本」如何定義、如何隨 ommd 版本演進，且與 REQ-029（model）/REQ-085（fast mode）之 alias 解析規則一致？（傾向：複用 REQ-029 alias 表，advisor 僅加 pairing 矩陣。）
- OQ-3：計費呈現。moda 無 subscription／usage-credits 概念；advisor token 於 moda 路徑如何計價、`/usage`（REQ-081）如何呈現、是否需新增欄位。
- OQ-4：Fable 同意流程（usage credits）在 moda 路徑是否有意義；若 Fable 在 moda 不可得，FR-157-12 應整體降級為「不可選」。
- OQ-5：feature-flag 不可得（FR-157-22）：以「端點實測支援」為唯一啟用條件是否可接受？或需新增 `advisorEnabled` 設定鍵。
- OQ-6：`/advisor off` 對 `advisorModel` 持久化的語意（CC 文件未述）；非互動模式下 `/advisor` 無參數的輸出格式（純文字行？JSON？）。
- OQ-7：subagent 繼承的落地細節——ommd 對應機制為 REQ-035（Agent 工具）或 REQ-084（agent view）？pairing 檢查對 fork/in-process teammate 是否同規則（CC 明文 subagents；forks 依 REQ-155/156 軸線另議）。
- OQ-8：Remote Control / desktop 表面不存在於 ommd；非互動模式僅需對齊 `-p` 語意。Remote Control 相關條文（背景會話、v2.1.260+ 閘門）在 ommd 是否整體 N/A，由 PM 裁決。
- OQ-9：AC-157-07 之重試次數上限是否等於 FR-157-08(2) 之「重送一次」，或採 REQ-156 FR-156-10 同款「最多兩次」。

# 依賴

- REQ-029（model／alias 解析）、REQ-085（fast mode，alias 對照）、REQ-119（prompt hook 模型 alias，解析規則一致性）
- REQ-031（usage JSON）、REQ-076（statusline `prompt_cache.*`）、REQ-081（`/usage` 總量）、REQ-076/031 缺省≠0 原則
- REQ-126（`/advisor` Tab 補全＋選單 Enter 語意；本 REQ 落地後該命令才有實體）
- REQ-156（prompt caching；FR-157-18 不得使其失效）、REQ-155（前綴穩定是 advisor 全對話傳遞的前提成本）
- REQ-035／REQ-084（subagent/Agent 機制，FR-157-11）
- REQ-036／REQ-062（背景任務；FR-157-03 背景會話語意之 ommd 對應）
- SA-156 裁決（handoff/SA-156-pm-ruling.md）：本 REQ 之 OQ-1 與其 Gate 1 同型，建議併同或比照辦理

# 里程碑

**M3（實驗性）**。前置：OQ-1 端點查證（platform）＋ PM 裁決；依賴 REQ-156 落地與否不影響本 REQ 撰寫，但 FR-157-18 之驗證受 REQ-156 進度影響。未經 PM 核准不得實作；Gate 未解除前不得排入整合。
