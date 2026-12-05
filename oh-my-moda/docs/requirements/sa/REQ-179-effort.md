# 功能說明

Claude Code 提供 session 級的推理強度（effort）控制：模型每次回應的推理深度可由使用者／管理員／模型預設三層決定，並有硬性上限。ommd 目前完全沒有這一層：

- `ommd` 無 `--effort` 旗標、無 `CLAUDE_CODE_EFFORT_LEVEL` 環境變數、無 `/effort` 斜線命令、settings 無 `effortLevel`／`modelSettings`／`maxEffortLevel` 鍵（未知鍵被靜默丟棄）。
- Agent（subagent）工具的 `effort` 參數（`low|medium|high|xhigh|max`）僅做驗證即丟棄（`crates/oh-my-moda-agent/src/tool/agent.rs`），不影響任何模型請求。
- 模型請求體（`crates/oh-my-moda-model/src/anthropic.rs`；`moda.rs`）不含任何 effort／reasoning 參數。
- 使用者無法控制推理深度，成本與延遲無從管理；與 CC 行為不一致。

本 REQ 規格化 ommd 對齊 CC 的 effort 控制：設定鍵、旗標、環境變數、斜線命令、跨檔案解析、硬性上限、以及把 effective effort 實際送到模型請求。

# Claude Code 行為（來源）

來源：https://code.claude.com/docs/en/settings-reference（2026-12-05 讀取；effort 相關條目 verbatim 引用如下）：

- `effortLevel`（Any file；`"low"|"medium"|"high"|"xhigh"`；預設 unset）：
  「Set a default effort level for models you haven't saved a level for. Lower levels are faster and cheaper… In a session attached to a remote worker, in a `-p` run, and in the Agent SDK, `/effort` applies to that session only.」
  同檔內模型已存檔位時，以已存檔位為準；跨檔案由「該模型的 `effortLevel` 或適用頂層 `effortLevel` 所在之最高優先檔」決定。
  **user settings 例外**：「In your user settings file, `~/.claude/settings.json`, Claude Code ignores this key for Opus 5.5, Sonnet 5.5, Haiku 5.5, Fable 5.2, and newer models.」
  覆寫順序：`--effort`（單次 session）> 本鍵；`CLAUDE_CODE_EFFORT_LEVEL` > `--effort`。
- `modelSettings`（Any file；v2.1.251+）：`{ "<model-name>": { "effortLevel"?: "low|medium|high|xhigh", "maxEffortLevel"?: "…|max", "autoCompactWindow"?: 數字|"auto"（v2.1.288+） } }`。CC 以 canonical 名寫入（alias／日期字尾／`[1m]`／供應商特定 ID 對映同一條目）；同檔內模型條目勝過頂層 `effortLevel`；跨檔逐模型解析。`maxEffortLevel` 欄位（v2.1.267+）僅覆蓋同來源內該模型；其他來源的上限仍適用。`/effort`／`/model` picker 儲存的檔位即寫入此鍵；`/effort auto` 清除該模型已存檔位。
- `maxEffortLevel`（Any file；頂層；`low|medium|high|xhigh|max`；`"max"`＝不設上限；預設 unset；跨檔取**最低**者勝）：「Cap the effort level a session can use, leaving lower levels available. Any higher level runs at the cap instead, including one from `/effort`, the `/model` picker, `--effort`, `CLAUDE_CODE_EFFORT_LEVEL`, a skill's or subagent's `effort` frontmatter, or the model's own default. Claude Code applies the cap itself before each request, so it holds on every provider.」可部署於 managed settings 強制組織上限。
- `--effort`：單次 session 旗標；優先於 `effortLevel` 與 `modelSettings`（但仍受 `CLAUDE_CODE_EFFORT_LEVEL` 與 `maxEffortLevel` 約束）。
- `CLAUDE_CODE_EFFORT_LEVEL`：環境變數；優先於 `--effort` 與設定檔。
- `/effort`（互動）：`/effort low|medium|high|xhigh|max|auto`；本機互動 session 將檔位**存入** `modelSettings`（v2.1.251 前寫入 `effortLevel`）；`-p`／遠端 worker／Agent SDK 僅當次 session 生效；`auto` 清除已存檔位；`/effort ultracode` 僅當次 session（ultracode 不在本 REQ 範圍）。
- 互動挑選器：`/model` 的 effort slider 與 `/effort` 同一儲存路徑。
- 另：`effortSettings` 中的 `autoCompactWindow`（per-model compaction window）屬 compaction 主題，不在本 REQ 範圍。

# 使用者故事

作為在 moda 端點上跑長任務的開發者，我希望：簡單任務用 low 省 token 與延遲、難題用 xhigh 換品質；管理員能用 managed `maxEffortLevel` 為全機構設上限；團隊可用 repo `.claude/settings.json` 為該專案設預設；`ommd -p` 批次跑用一次性 `--effort high`；不必記任何 moda 私有參數，且 subagent 的 effort 不會被靜默丟棄。

# 功能需求 (FR)

- FR-179-01：settings 新增 `effortLevel`（Any file；`low|medium|high|xhigh`；預設 unset）。解析：同檔內，模型在 `modelSettings` 有 `effortLevel` 者用之；否則用頂層 `effortLevel`。跨檔：對每個模型，找出「該模型有 `effortLevel` 或該檔有頂層 `effortLevel`」的最高優先檔，該檔決定（managed > project local > project > user）。user settings 中此鍵對 "Opus 5.5／Sonnet 5.5／Haiku 5.5／Fable 5.2 與更新模型" **不復刻** CC 的忽略特例（PM 裁決 2026-12-05；記錄為 CC 偏差，見本檔「開放問題（PM 裁決 2026-12-05，backlog fbf394f）」之 OQ-2）。
- FR-179-02：settings 新增 `modelSettings`（Any file；object：`{ "<model>": { "effortLevel"?, "maxEffortLevel"? } }`）。鍵為模型名；比對前以 ommd 既有解析流程正規化（PM 裁決 2026-12-05：僅 alias 解析＋原名精確比對，共用既有 `resolve_model_alias()`（`crates/oh-my-moda-config/src/settings.rs`，非 REQ-177 新 helper）；**不做** dated／`[1m]` 歸一；無法對映時以字面比對＋debug log）。`effortLevel` 值域同上。`maxEffortLevel` 欄位值域 `low|medium|high|xhigh|max`。
- FR-179-03：settings 新增頂層 `maxEffortLevel`（Any file；同上值域；預設 unset＝無上限）。跨檔取**最低**上限（任一來源設了更低上限即勝出，含 user 層低於 managed 以外各層之原則——CC 語意為「lowest cap applies」）。上限於**每次請求發出前**套用，壓低任何來源的檔位：`/effort`、`--effort`、`CLAUDE_CODE_EFFORT_LEVEL`、skill／subagent frontmatter `effort`、模型自身預設。`"max"`＝該來源不設限（其他來源的上限仍適用）。per-model 的 `modelSettings.<model>.maxEffortLevel` 於**同一 settings 來源**內取代該模型的該來源頂層上限；其他來源的上限仍適用。
- FR-179-04：CLI 旗標 `--effort <low|medium|high|xhigh|max>`（`ommd` 主入口）。優先級高於 `effortLevel`／`modelSettings`，低於 `CLAUDE_CODE_EFFORT_LEVEL`；受 `maxEffortLevel` 上限約束。
- FR-179-05：環境變數 `CLAUDE_CODE_EFFORT_LEVEL`（同值域）。優先於 `--effort` 與所有 settings 檔；受 `maxEffortLevel` 上限約束。`-p` 與互動皆有效。
- FR-179-06：`/effort` 斜線命令（互動模式）：`/effort <level>` 設定當次 session 檔位；`/effort auto` 清除本模型已存檔位（刪除 `modelSettings.<model>.effortLevel`，保留其他欄位與頂層 `effortLevel`）；`/effort` 無參數時顯示目前 effective 檔位與來源（哪個檔／旗標／環境變數）。寫入時沿用既有 settings 寫入器（JSON 讀-改-寫、保留未知鍵；PM 裁決 2026-12-05）。本機互動 session 儲存至 user settings 的 `modelSettings[<canonical model>].effortLevel`（對齊 CC ≥2.1.251）；`-p` 與「attach 至 remote/agent session」者僅當次 session 生效、不寫檔。（ommd 目前無 remote-attach 態，此語意以 `-p` 為界。）
- FR-179-07：effective effort 計算順序（每次發出模型請求前）：取檔位（env > flag > per-model/頂層 `effortLevel` 解析）→ 套用上限（各來源 `maxEffortLevel` 最低者，含 per-model 取代同來源頂層規則）→ 送出。`-p` 與互動一致。
- FR-179-08：Agent（subagent）工具的 `effort` 參數從「驗證後丟棄」改為傳遞：subagent 啟動時以其 `effort`（未設則繼承主 session effective 檔位）作為該 subagent 全部請求的檔位；仍受全域／per-model `maxEffortLevel` 上限約束（CC 明文涵蓋 subagent `effort` frontmatter）。欄位值域維持 `low|medium|high|xhigh|max`（現行驗證不變），但文件修正：`max` 表示「此 subagent 要求最高檔位」（仍受上限）。
- FR-179-09：**送出層（OQ-1 已裁決，2026-12-05）**：wire 欄位為 **`reasoning_effort`**，且僅對 moda／OpenAI-compatible 端點送出（hosted vLLM 原生欄位，經 LiteLLM 透傳；moda `/v1/messages` 亦實測接受並生效）。`output_config.effort`（Anthropic 直連）**不送出**；`wire_effort()` 內部保留「endpoint 分派（moda/OpenAI-compat → `reasoning_effort`；未來 anthropic-direct → `output_config.effort`）」的隔離點與 `TODO`，分派邏輯不在本 REQ 實作範圍。值映射：`low→low`、`medium→medium`、`high→high`；**`xhigh`／`max` 暫不送出**——送出層僅放行 `low|medium|high`，`xhigh`／`max` 待 AC-179-08b 以 WireMock 實測通過後再放行（PM 裁決 2026-12-05）。**已知 per-model 差異**：`Mistral-Large-3-675B-Instruct-2512` 的 `additional_drop_params` 含 `reasoning_effort`，會被 LiteLLM 靜默丟棄（實測：HTTP 200 但無 reasoning output）；此為 moda 端點已知差異，**不得**對此模型報錯，但 `--debug` 須對「已知會 drop `reasoning_effort` 的模型清單」（目前：`Mistral-Large-3-675B-Instruct-2512`，清單隨 moda 平台資訊更新）輸出一行 warning（指出該模型會忽略此欄位）。**不得**送出其他任何 effort 相關欄位（`thinking.*`、`output_config` 一律不送）。證據：handoff/REQ-179-oq1-wire-evidence.md（Lead 四路查證＋本機實測，2026-12-05）。
- FR-179-10：診斷：`--debug` 輸出含一行 `effort: <effective> (source: <env|flag|settings:<file>|model-settings:<file>|default>, cap: <cap|none>)`；`/effort` 無參數輸出同內容。不得洩漏其他 settings 內容。
- FR-179-11：範圍外（明確）：`ultracode`（PM 裁決 2026-12-05：另案）、`/effort` 的 picker UI 整合、`autoCompactWindow`（PM 裁決 2026-12-05：另案，不併 REQ-176）、`advisor` 相關 effort、user-settings user-model 例外復刻（OQ-2 已裁決不復刻）。

# 非功能需求

- NFR-179-01：effort 解析不得增加模型請求延遲（純設定解析，微秒級）。
- NFR-179-02：無任何 effort 設定時，請求 body 與現行逐 byte 相同（向後相容；不得新增預設 effort 欄位）。
- NFR-179-03：非法值（settings／env／flag）→ 明確錯誤訊息（指名來源與值），`-p` 非零退出；互動模式拒絕套用並續用既有值。
- NFR-179-04：設定熱更新沿用現行 settings 監看語意（FR-179-01～03 的鍵與其他鍵同等）。

# 驗收條件（可測試）

- AC-179-01：`settings.json` 設 `"effortLevel": "low"` → `--debug` 顯示 `effort: low (source: settings:<path>, cap: none)`；請求組裝層測試斷言 effective=low。
- AC-179-02：project settings 設 `high`、user settings 設 `low`、無 env/flag → 用 project 的 `high`（project 勝出）；反之 user 設 high/project 設 low → low。
- AC-179-03：`--effort high` 覆寫 user `low`；`CLAUDE_CODE_EFFORT_LEVEL=xhigh` 覆寫 `--effort high`。
- AC-179-04：user 設頂層 `maxEffortLevel: "medium"`＋env `CLAUDE_CODE_EFFORT_LEVEL=xhigh` → effective `medium`，且 `--debug` 標 `cap: medium`。
- AC-179-05：user 設 `modelSettings: {"claude-opus-5-5": {"effortLevel": "low"}}`、頂層 `effortLevel: "high"` → 該模型用 `low`，其他模型用 `high`；`--effort xhigh` 於上限 `maxEffortLevel:"medium"`（任一檔）下仍得 `medium`。
- AC-179-06：`/effort high` 後 `~/.claude/settings.json`（或測試隔離的 config dir）出現 `modelSettings.<model>.effortLevel: "high"`；`/effort auto` 後該鍵的 `effortLevel` 欄位消失、其他模型條目不動、頂層 `effortLevel` 不動。
- AC-179-07：`ommd -p` 帶 `--effort high` 時 `modelSettings` 不被寫入（僅當次 session）。
- AC-179-08（解析層）：Agent tool 傳 `effort: "low"` 的 subagent，其內部 effective effort 解析為 low（以 FR-179-10 debug 輸出／內部狀態斷言）；未傳 effort 的 subagent 繼承主 session effective 檔位；全域 `maxEffortLevel: "medium"` 時傳 `max` 的 subagent 解析為 medium。（wire 送出行為見 AC-179-08b）
- AC-179-08b（OQ-1 裁決後，WireMock 驗證）：以 WireMock（mock server，不打真 moda 端點）斷言：Agent tool 傳 `effort: "low"` 的 subagent，其請求 body 含 `reasoning_effort: "low"`；未傳 effort 的 subagent 請求亦帶 effective 檔位；全域 `maxEffortLevel: "medium"` 時傳 `max` 的 subagent 實際以 `medium` 送出；`xhigh`／`max` 在放行前不得出現在送出 body 中（WireMock 斷言 `reasoning_effort` 缺省或不為 xhigh/max）；`output_config`／`thinking` 欄位不得出現在 body。xhigh／max 放行與否以本 AC 實測為準（PM 裁決 2026-12-05）。
- AC-179-09：無任何 effort 設定時，mock server 收到的請求 body 與改動前完全一致（回歸）。
- AC-179-10：非法值：`--effort bogus` → 非零退出＋ stderr 指名旗標；settings 內 `effortLevel: "bogus"` → 啟動警告＋該鍵忽略＋其餘設定生效。

# 開放問題（PM 裁決 2026-12-05，backlog fbf394f；OQ-1 追加裁決 2889e8e）

- OQ-1【已裁決，PM 2026-12-05，backlog 2889e8e】wire 介面：**採 (a)**——moda 端點送 `reasoning_effort`（僅 moda／OpenAI-compatible 端點）；`output_config.effort` 不送（moda 靜默丟棄，實測 HTTP 200 無錯誤）；`wire_effort()` 保留 endpoint 分派隔離點＋TODO（未來直連 Anthropic 時分派 `output_config.effort`）。依據：handoff/REQ-179-oq1-wire-evidence.md（Lead 四路查證＋本機實測）。**xhigh／max 先不放行**（僅 low|medium|high），待 AC-179-08b（WireMock）實測通過後再由 PM 決定放行。**Mistral-Large-3 靜默丟棄 `reasoning_effort`**（additional_drop_params）＝ per-model 已知差異，FR-179-09 已註記並要求 `--debug` warning（已知模型清單）。**moda 平台官方書面確認降為非阻塞追蹤項**（不擋實作與驗收；由 PM／使用者向平台取得①②③，見證據文件 §5）。AC-179-08b 驗收方式改為 WireMock 斷言 body 含 `reasoning_effort`，不打真 moda 端點。
- OQ-2【CC 特例】CC 對 user settings 的 `effortLevel` 於 Opus/Sonnet/Haiku 5.5 與 Fable 5.2+ 忽略：**PM 裁決（2026-12-05）：不復刻，記錄為 CC 偏差。**
- OQ-3【模型名對映】`modelSettings` 鍵 canonical 化深度：**PM 裁決（2026-12-05）：僅 alias 解析＋原名精確比對（共用既有 `resolve_model_alias()`，非 REQ-177 新 helper），不做 dated／`[1m]` 歸一。**
- OQ-4【`/effort` 持久化寫檔】：**PM 裁決（2026-12-05）：沿用既有 settings 寫入器（JSON 讀-改-寫、保留未知鍵）。**
- OQ-5【ultracode】：**PM 裁決（2026-12-05）：另案。**
- OQ-6【`autoCompactWindow`】：**PM 裁決（2026-12-05）：另案，不併 REQ-176。**

# 相依

- REQ-011-config-layers.md（Any file 層級語意、settings 合併與錯誤處理）
- REQ-003／REQ-018（slash 命令機制；`/effort` 需要）
- REQ-177-model-overrides.md（modelOverrides 與 managed 勝出語意參考；REQ-177 明文不含 modelSettings，canonical 化沿用既有 `resolve_model_alias()`，非 REQ-177 新增 helper）
- REQ-174-fallback-model-chain.md／REQ-175-model-allowlist.md（modelSettings 同檔解析一致性）
- subagent effort 傳遞落點：`crates/oh-my-moda-agent/src/tool/agent.rs`（Agent 工具 `effort` 參數，自「驗證後丟棄」改為生效並受上限約束）；subagent 機制見 REQ-006-subagents（REQ-007 為 skills，與本 REQ 無關，移除該依賴）
- PARITY-claude-code.md（缺口清單需回填）

# 建議里程碑

**M4**（PM 裁決 2026-12-05；與 REQ-178 同批候選；依賴 REQ-174／175／177 的模型解析鏈與 canonical 化 helper）。**未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。**

# 變更紀錄

- 2026-12-05：初版（SA 巡檢新增；來源：https://code.claude.com/docs/en/settings-reference（2026-12-05 讀取，effortLevel／modelSettings／maxEffortLevel 條目逐字擷取）；ommd 現況：無 `--effort`／`CLAUDE_CODE_EFFORT_LEVEL`／`effortLevel`／`modelSettings`／`maxEffortLevel`／`/effort`，Agent 工具 `effort` 參數驗證後丟棄，model 請求 body 無 effort 欄位；與 REQ-174/175/177 同屬「模型請求參數族」）。
- 2026-12-05：PM 裁決（backlog fbf394f，Source=sa、Pending、Medium／M4）：OQ-1 阻塞（wire 介面待 Lead 轉 moda 平台確認；未回覆前 FR-179-09 降級為解析＋debug 警告＋`wire_effort()` 隔離，不得送出新欄位）；OQ-2 不復刻 user settings 忽略特例（記錄為 CC 偏差）；OQ-3 僅 alias 解析＋原名精確比對（共用既有 `resolve_model_alias()`，非 REQ-177 helper；不做 dated／`[1m]` 歸一）；OQ-4 沿用既有 settings 寫入器（JSON 讀-改-寫、保留未知鍵）；OQ-5 ultracode 另案；OQ-6 autoCompactWindow 另案（不併 REQ-176）。里程碑定為 M4。REQ 內文未受影響之 FR/AC 不變。
- 2026-12-05：PM OQ-1 裁決（backlog 2889e8e；證據 handoff/REQ-179-oq1-wire-evidence.md，Lead 四路查證＋本機實測）：(1) wire_effort() 送 `reasoning_effort`（僅 moda／OpenAI-compat 端點）；(2) `output_config.effort` 不送，保留隔離點＋TODO 供未來直連 Anthropic 分派；(3) AC-179-08b 改以 WireMock 斷言 body 含 `reasoning_effort`，不打真 moda 端點；(4) Mistral-Large-3（additional_drop_params 含 reasoning_effort）靜默丟棄＝per-model 已知差異，FR-179-09 註記並加 `--debug` warn（已知模型清單）；(5) `xhigh`／`max` 先僅 low|medium|high 放行，待 AC-179-08b 實測後再放行；(6) moda 平台官方書面確認降為非阻塞追蹤項。FR-179-09／AC-179-08／AC-179-08b／OQ-1 同步更新。
