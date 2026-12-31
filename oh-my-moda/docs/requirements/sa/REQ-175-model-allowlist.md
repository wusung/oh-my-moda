# 功能說明

Claude Code（v2.1.175 起 `enforceAvailableModels`、v2.1.283 起 `deniedModels`／`availableModelsMatch`）提供一組模型選擇管控鍵，讓組織把「可選用哪些模型」收斂為政策：

1. `availableModels`（array of model aliases or IDs）：允許清單。限制主 session、subagent、skill、advisor 的模型選擇；`/model`、`--model`、settings 的 `model` 鍵皆受約束；不在清單內的模型無法被選用。
2. `availableModelsMatch`（`"prefix"` | `"exact"`，Managed only）：清單中 model ID 條目的比對方式；預設 `prefix`（`claude-opus-5` 亦允許 `claude-opus-5-5` 等延伸版本）。
3. `deniedModels`（array，Managed only）：封鎖清單，即使 `availableModels` 允許也一律不可選；`/model` 隱藏之；Default 亦不得跑被封鎖模型。
4. `enforceAvailableModels`（boolean）：Default 選項在清單外時，改解析為清單中第一個可用模型；無此鍵時 Default 可能落在清單外。

這是政策（governance）功能：managed settings 部署後，開發者無法以個人設定繞過。ommd 現況：**沒有任何模型允許／封鎖清單**——`--model`、`/model`、`model.name`、`resolve_model_alias()` 皆不受限；moda gateway 上任何可呼叫的模型皆可直接指定。

ommd 現況（2026-12-05 實測）：
- `crates/oh-my-moda-config/src/settings.rs`：無 `availableModels`／`deniedModels`／`availableModelsMatch`／`enforceAvailableModels` 任何解析；頂層未知鍵被靜默忽略（無 `deny_unknown_fields`）。
- 模型選擇路徑：`--model` CLI → `/model` slash（`main.rs:2279`，列出 endpoint `list_models()` 全部模型、不過濾）→ `settings.model.name` → `ANTHROPIC_MODEL` env → 預設 `"moda"`；`resolve_model_alias()` 僅改寫 `opus`/`sonnet`/`haiku` 字面值（BOOT-3-redo）。
- `resolve_model_alias` 有明確測試（settings.rs:982+）：alias 未設 env 保留字面值、物件形式不解 alias。
- `merge_and_validate`：規則陣列以 managed 前置拼接；純量以 file 層勝出（ommd 既有限制，見 REQ-173）。
- 無 managed 政策鍵的概念性例外：現有 managed 層僅拼接 `permissions.*` 規則。

本 REQ 規格化四個鍵在 ommd 的語意、比對規則、與 managed/file 層的互動，以及與 REQ-174（fallbackModel）的交叉約束。

# Claude Code 行為（來源）

來源一（settings 參考，`availableModels` 條目），逐字原文：

> availableModels — Restrict which models people can select for the main session, subagents, skills, and the advisor. A managed list constrains /model, --model, and the model key in a developer's own files; a model outside it can't be selected. With the default prefix matching, this doesn't touch the Default option on its own; pair it with enforceAvailableModels for that.
>
> Scope: Any file. Deploy it in managed settings to enforce it for an organization.
>
> Type: array of model aliases or IDs
>
> Default: unset, so every model is available
>
> This example lets people select only Sonnet and Haiku models:
> settings.json
> { "availableModels": [ "sonnet", "haiku" ] }
>
> A model ID entry such as "claude-opus-5" also permits later versions that extend it, such as Opus 5.5. To block one of those versions, use deniedModels. To make each model ID entry permit only the version it names, use availableModelsMatch. See Restrict model selection. For third-party provider IDs, see Pin models for third-party deployments.

【來源: https://code.claude.com/docs/en/settings（settings reference → availableModels，2026-12-05 讀取）】

來源二（settings 參考，`availableModelsMatch` 條目），逐字原文：

> availableModelsMatch — Choose how availableModels entries match model IDs. By default a model ID entry also permits later versions that extend it, so "claude-opus-5" permits Opus 5.5. With "exact", each model ID entry permits only the version it names, so a newer version of that model stays blocked until you list it. Requires Claude Code v2.1.283 or later.
>
> Scope: Managed. Claude Code ignores the key in user, project, and local settings and in --settings, with a warning
>
> Type: string, one of:
> - "prefix": a model ID entry permits its version and any model ID that extends it with another segment
> - "exact": a model ID entry permits only the version it names, so "claude-opus-5" permits Opus 5 but not claude-opus-5-5. An entry such as "claude-opus-4-5" also permits its dated Anthropic model ID claude-opus-4-5-20251101. A family alias such as "opus" still permits the whole family unless another entry names a model in that family.
>
> Claude Code ignores best, opusplan, and default entries
>
> Default: "prefix"

【來源: https://code.claude.com/docs/en/settings（settings reference → availableModelsMatch，2026-12-05 讀取）】

來源三（settings 參考，`enforceAvailableModels` 條目），逐字原文：

> enforceAvailableModels — The /model picker has a Default option, and default model setting describes the model it resolves to. An availableModels allowlist limits the models you can name, but with the default prefix matching it doesn't remap your account type's default, so Default can still resolve to a model outside the list. This key closes that gap. Requires Claude Code v2.1.175 or later. When your organization deploys any managed settings, Claude Code reads this key from the managed source alone and ignores it in your other files.
>
> Scope: Any file
>
> Type: Boolean
>
> true: when Default would resolve to a model outside availableModels, Claude Code resolves it to the first available model in the list
> false: this key doesn't change how Default resolves
>
> Default: false
>
> This key has no effect when availableModels is unset or empty. See Enforce the allowlist for the Default model.

【來源: https://code.claude.com/docs/en/settings（settings reference → enforceAvailableModels，2026-12-05 讀取）】

來源四（settings 參考，`deniedModels` 條目），逐字原文：

> deniedModels — Block specific models, with or without an availableModels allowlist and even when that list permits them. Claude Code hides a blocked model from the /model picker, and the model can't be selected anywhere availableModels is enforced. A session on the Default option doesn't run a blocked model either, as Block specific models or versions describes. Requires Claude Code v2.1.283 or later.
>
> Scope: Managed. Claude Code ignores the key in user, project, and local settings and in --settings, with a warning
>
> Type: array of model aliases or IDs
>
> A family alias such as "opus" blocks every model in that family
> A model ID such as "claude-opus-5-5" blocks that version in every spelling, including dated and provider-specific IDs
> A model ID with no minor version, such as "claude-opus-5", also blocks later minor versions such as Opus 5.5. Write "claude-opus-5-0" to block Opus 5 alone
> best, opusplan, and default entries are ignored
>
> Default: unset, so no model is blocked

【來源: https://code.claude.com/docs/en/settings（settings reference → deniedModels，2026-12-05 讀取）】

來源五（CC 2.1.356 實測與文件，2026-12-23；隔離 HOME、本機 stub，看實際送出的 `model`）：

`enforceAvailableModels`（使用者層另設 `availableModels: ["haiku"]`，不指定 `--model`）：

| managed 設定 | 使用者層 enforce | 送出的模型 |
|---|---|---|
| 沒有檔案，或內容為 `{}` | `true` | haiku（生效） |
| `{"cleanupPeriodDays":30}` | `true`（使用者層或專案層） | 帳號預設模型（**使用者層的值被忽略**，沒有警告） |
| `{"enforceAvailableModels":false}` | `true` | 帳號預設模型 |
| `{"enforceAvailableModels":true}`，清單只在使用者層 | 未設 | 帳號預設模型（沒有生效） |
| 清單與 enforce 都在 managed | `false` 或未設 | haiku（生效） |

與文件一致：「When your organization deploys any managed settings, Claude Code reads this key from the managed source alone and ignores it in your other files.」

subagent 的模型（主會話為 `claude-opus-5-5`）：

| Agent 工具 `model` | 定義 `model` | `CLAUDE_CODE_SUBAGENT_MODEL` | 送出的模型 |
|---|---|---|---|
| — | — | — | 主會話模型 |
| — | `haiku` | — | haiku |
| — | `inherit` | — | 主會話模型 |
| `sonnet` | `haiku` | — | sonnet |
| — | — | `claude-sonnet-5` | `claude-sonnet-5` |
| — | `inherit` | `claude-sonnet-5` | 主會話模型 |
| — | `haiku` | `claude-sonnet-5` | haiku |
| `inherit` | — | — | 不啟動，參數驗證錯誤（只接受別名） |
| `haiku`，或定義為 `haiku`，但不在允許清單 | | — | **改用主會話模型**，不拒絕 |

【來源: https://code.claude.com/docs/en/sub-agents「Choose a model」「When an allowlist blocks a subagent model」】

# 使用者故事

作為以 managed settings 部署 ommd 給團隊的管理者，我希望限制可選模型（例如僅允許 Sonnet／Haiku、封鎖特定高成本或未審核模型），讓開發者無論是 `--model`、`/model`、settings 還是 Default 解析結果都無法繞過；同時一般使用者在未設清單時行為完全不變。

# 功能需求 (FR)

- FR-175-01（鍵與型別）：ommd settings 新增：(a) `availableModels`：array of string（別名或模型 ID）；(b) `deniedModels`：array of string；(c) `availableModelsMatch`：string，`"prefix"`（預設）或 `"exact"`；其他值視為 `"prefix"`＋一條 stderr 警告；(d) `enforceAvailableModels`：bool，預設 `false`。型別錯誤的鍵（如 `availableModels: "sonnet"`）視為未設＋警告，不得 panic。
- FR-175-02（層序——policy 鍵）：`availableModelsMatch` 與 `deniedModels` 為 **Managed only**：僅 managed 層生效；出現於 file 層時忽略該鍵並輸出一條 stderr 警告（對齊 CC「ignores the key in user, project, and local settings and in --settings, with a warning」）。`enforceAvailableModels`：當 managed 層存在時，僅讀 managed 層（其餘層忽略）；無 managed 層時讀 file 層。**「managed 層存在」指 managed 設定檔存在且至少有一個鍵，不論有沒有設 `enforceAvailableModels`**；此時 managed 沒設該鍵就視為 `false`，file 層的值忽略並輸出一條警告（警告為 ommd 自訂，CC 沒有提示）。managed 檔不存在或內容為 `{}` 時讀 file 層。`availableModels`：managed 層設定時優先生效且 file 層同鍵被忽略（含警告）。（以上層序經 PM 2026-12-05 OQ-1 裁決接受：政策鍵語意，對齊 CC；偏離 ommd 純量 file-wins 慣例已獲核准）
- FR-175-03（比對語意 `prefix`，預設）：條目 `E` 允許模型 ID `M`，若 (a) `M == E`；或 (b) `M == E + "-" + <一個或多個 `[0-9a-z.-]+` 片段>`（即 `M.starts_with(E + "-")`，如 `claude-opus-5` 允許 `claude-opus-5-5`、`claude-opus-5-20250901`）；或 (c) `E` 為家族別名 `opus`／`sonnet`／`haiku` 且 `M` 落在該家族（判定：先對 `M` 做 `resolve_model_alias` 前後各測，任一等於 `E` 的別名解析值，或 `M` 字面以 `claude-<family>-` 開頭且 `<family>` 與 `E` 一致，視為同家族）；或 (d) 請求字面值（未解析前）即等於 `E`（如使用者輸入 `--model sonnet` 且清單有 `sonnet`）。比對皆為 ASCII 大小寫敏感（與 CC 模型名慣例一致）。
- FR-175-04（比對語意 `exact`）：`M` 恰等於 `E` 時允許；此外 `E` 形如 `<name>-<major>-<minor>`（如 `claude-opus-4-5`）時亦允許 `M == E + "-" + <8 位日期>`（如 `claude-opus-4-5-20251101`）；家族別名 `opus`／`sonnet`／`haiku` 仍允許整個家族（除非清單另有指定該家族中模型之條目——見 FR-175-06）。`best`／`opusplan`／`default` 為保留字條目，一律忽略。
- FR-175-05（deniedModels 語意）：deny 命中時（比對規則同 FR-175-03/04，其中「無次版本號的 ID（如 `claude-opus-5`）同時封鎖後續次版本（`claude-opus-5-5` 等）；含次版本 ID（`claude-opus-5-0`）僅封鎖該版本」），該模型：(a) 不出現在 `/model` 清單；(b) 不可由 `/model <name>` 選入；(c) 不可由 `--model`／`settings model.name`／env 指定啟動；(d) 不得作為 Default 解析結果執行；(e) 不得作為 `fallbackModel` 鏈條目使用（resolve 時剔除，聯 REQ-174）。deny 優先於 allow、優先於 Default。
- FR-175-06（allow ∩ deny）：deny 勝出（any-true-denies）。`availableModels` 空陣列＝未設（＋警告，見 OQ-2）；非空時，未命中清單者一律不可選（含 Default），除非……無例外——deny 只增不減。exact 模式下家族別名仍放行整家族之例外照 CC 原文（FR-175-04）。**PM 2026-12-05（SA-177 OQ-3 裁決）：本 REQ 之 allow/deny/denylist 判定所用之 `M` 一律為使用者所選的邏輯模型名（modelOverrides 映射前），不受 wire 名映射影響；與 REQ-177 FR-177-07 互相標註，兩 REQ 同批派工、交叉驗收。** **PM 2027-01-01 修訂（lead 提出，D-411）：封鎖（`deniedModels`）判定除使用者所選的名稱外，也比對 `modelOverrides` 改寫後的實際名稱，任一命中即封鎖；允許清單（`availableModels`）判定維持上述裁決（只看映射前）。理由：否則使用者設定可繞過 managed 封鎖。本修訂取代上句中 deny 部分。** **封鎖檢查在請求送出前單一把關，涵蓋所有送出路徑，已知含：自訂供應商下的 `--model moda/<名>`、`modelOverrides`、auto 模式分類器模型、safeguard 替代模型、代理取模型清單失敗時、`--continue` 時代理定義已刪除（D-411）。**
- FR-175-07（Default 與 enforceAvailableModels）：Default 解析順序沿用現行（`model.name` → `ANTHROPIC_MODEL`/`~/.claude/settings.json env` → `"moda"`）。`enforceAvailableModels=true` 且 `availableModels` 非空且 Default 解析結果**不在**清單內 → Default 改解析為**清單中第一個**在「deny 不封鎖」前提下可用的條目；無任何可用條目 → 啟動失敗並輸出明確錯誤（含清單內容與被 deny 者，不含憑證）。`false`（預設）→ Default 維持原解析，不因清單改道。
- FR-175-08（非 Default 的不合規請求）：`--model X`／`settings model.name=X`／`/model X` 中，`X` 不在清單內或被 deny → (a) 啟動路徑：拒絕啟動，exit ≠ 0，stderr 列出允許清單（不洩漏 managed 內容以外的資訊，清單本身可列）；(b) `/model` 路徑：拒絕切換、stderr 說明、維持現值。（嚴格度 PM 2026-12-05 OQ-5 裁決：**fail-closed**，不採「警告後仍用」；不合規 `model.name`／`--model` → 啟動失敗；可修正設定恢復。） **PM 2027-01-01（D-415，照 CC 文件）：`OMMD_MODEL` 與模型別名環境變數指向的模型同樣受 `availableModels` 限制，依所在路徑的既有規則處理（啟動與 `--model` 相同；子代理依本節替代規則）。**
- FR-175-09（`/model` 清單過濾）：`/model`（無參數）列出 endpoint 模型時，過濾掉不在 `availableModels`（若設）或命中 `deniedModels` 者；被過濾者不顯示（CC 隱藏語意）；全數被過濾時顯示明確訊息而非空清單。
- FR-175-10（與 fallbackModel 的交叉）：FR-174（REQ-174）的 chain 解析時，剔除不在清單／被 deny 的條目並發一條警告；全部剔除 → 鏈視同未設。**PM 2026-12-05 OQ-7 裁決：本條承接 FR-174-13；REQ-174 與 REQ-175 必須同批派工並交叉驗收（FR-174-13 ↔ FR-175-10）。**
- FR-175-11（subagent／skills）：subagent 與 skill 的模型參數同受本清單約束（CC："main session, subagents, skills, and the advisor"）。
  - (a) subagent（含 `context: fork` 的 skill）：檢查對象是依 FR-175-16 選出的模型。不在允許清單或被 deny 時，不拒絕啟動，改用上層會話的模型（FR-175-16 第 4 項），並在 stderr 警告：每次啟動恰一行，指出原模型與替代模型，格式依 FR-175-13。選出的本來就是上層會話模型時，不再檢查，也不警告。（PM 2026-12-23 裁決 OQ-8，由 D-166 實作）
  - (b) 在目前會話內執行的 skill：維持原規定，違規時該次執行拒絕並報錯。OQ-8 的裁決不含此項。
  - (c) CC 會先把被擋的家族別名換成清單內同家族的最新版本；ommd 不納入，一律用上層會話的模型。
- FR-175-12（生效時點與一致性）：全部於 settings 載入時計算並快取；無熱更新；子行程（subagent）繼承相同清單。決定性：相同輸入 → 相同結果。
- FR-175-13（警告管道）：所有警告單行、stderr、無機密、經 `warning_lines()`；`--output-format json` 的 stdout 不受污染。
- FR-175-14（向後相容）：未設任何清單鍵時，啟動、`/model`、`--model`、`model_name()` 行為與現行逐位元一致；既有 `resolve_model_alias` 測試全數不受影響。
- FR-175-15（型別與錯誤處理）：四鍵型別錯誤 → 各自視為未設＋一條警告；不得 panic、不得 fail-closed（本 REQ 不改變權限 fail-closed 語意）。
- FR-175-16（subagent 模型的優先序；供 D-166）：依序取第一個有值者，選出的模型必須實際用於子代理的每次請求：
  1. Agent 工具呼叫的 `model` 參數。只接受別名；`inherit` 或其他值 → 參數錯誤，不啟動（照 CC）。
  2. agent 定義的 `model` 欄位。值域依 REQ-035 OQ-2 裁決；`inherit` 表示直接採用第 4 項，不再看第 3 項。
  3. 子代理模型環境變數（FR-175-17，SA-425）。不在 D-166 範圍。
  4. 啟動它的會話的模型；巢狀子代理為上一層子代理的模型。

  fork 子代理一律使用啟動它的會話的模型。別名解析與主會話相同；CC「同家族別名沿用主會話版本」的規則不納入。
- FR-175-17（SA-425，`CLAUDE_CODE_SUBAGENT_MODEL`）：值為別名或完整模型名；`inherit` 或空值視同未設。只在 Agent 工具未給 `model` 且定義沒有 `model`（含 `inherit`）時生效。內建 `Explore`、`Plan` 不受此變數單獨影響。選出的模型仍受 FR-175-11 (a) 檢查。
  - **PM 2027-01-01（lead 裁決）：** 值來自專案層或 local 層 settings 的 `env` 時，限制比照 repo 內的代理定義：不得換供應商。`_FORCE` 同。
- FR-175-18（SA-425，`CLAUDE_CODE_SUBAGENT_MODEL_FORCE`）：值為 `1` 或 `true` 時啟用（`0` 不啟用）。啟用後：
  - 忽略定義的 `model`（含 `inherit`）；`Agent` 工具的 schema 不提供 `model` 參數。
  - 所有非 fork 子代理（含 `Explore`）用 `CLAUDE_CODE_SUBAGENT_MODEL`；未設或 `inherit` 時用啟動它的會話的模型。
  - fork 與 `model: inherit` 的 fork 型 skill 仍用啟動它的會話的模型〔文，未實測〕。
  - ommd 自訂（須 PM 核准）：變數名沿用 `CLAUDE_CODE_*`；是否另收 `OMMD_*` 見 OQ-10。

# 非功能需求
- NFR-175-01：清單比對為純記憶體運算，啟動路徑增加 < 1ms。
- NFR-175-02：未設任何鍵時零行為變更（FR-175-14）。
- NFR-175-03：警告行單行、無機密、無 ANSI（FR-175-13）。
- NFR-175-04：判定決定性（同輸入同輸出）；無隨機、無網路。

# 驗收條件（可測試）
- AC-175-01：`availableModels: ["sonnet"]`，`--model opus` → 退出非 0；stderr 列出允許清單 `sonnet`。
- AC-175-02：`availableModels: ["sonnet"]`，settings `model.name="sonnet"` → 正常啟動；`/model` 僅列出清單內模型。
- AC-175-03：managed 設 `deniedModels: ["claude-opus-5-5"]`、file 設 `availableModels: ["opus"]` → `claude-opus-5-5` 不可選（deny 勝出）；`/model` 過濾之。
- AC-175-04：`deniedModels` 出現在 file 層（非 managed）→ 該鍵被忽略＋恰一條警告。
- AC-175-05：`availableModelsMatch: "exact"`、`availableModels: ["claude-opus-5"]` → `--model claude-opus-5-5` 被拒；`--model claude-opus-5-20250901` 被允許（dated 例外，OQ-4）。
- AC-175-06：預設 prefix：`availableModels: ["claude-opus-5"]` → `claude-opus-5-5` 允許。
- AC-175-07：`enforceAvailableModels: true`、`availableModels: ["haiku"]`、無 `--model`、settings 無 model → 啟動使用 `haiku`（清單第一個）；stderr 一行 notice（Default 已被改道，含原解析值與新值）。
- AC-175-08：`enforceAvailableModels` 於 managed 設 `true`、file 設 `false` → 以 managed 為準（file 值忽略＋警告）。
- AC-175-09（PM 2027-01-01 修訂）：`availableModels: []` 或只含保留字 → 只有 managed 指定的預設模型可用；managed 沒指定 → 啟動失敗並說明原因與解法。
- AC-175-10：`fallbackModel: ["a","b"]`＋`availableModels: ["a"]` → chain 僅 `["a"]`，警告一條。
- AC-175-11：主會話模型為 `sonnet`、清單為 `["sonnet"]`，子代理的 `model` 為 `opus`（分別由工具參數、定義指定）→ 子代理啟動成功，stub 收到的子代理請求 `model` 為主會話模型，沒有送出 `opus` 請求；stderr 恰一行警告，含原模型與替代模型；主會話後續請求的模型不變。被 `deniedModels` 封鎖時結果相同。未指定模型的子代理 → 沒有警告。
- AC-175-12：未設任何鍵 → `cargo test --workspace` 全過；`--model x` 行為同現行。
- AC-175-13：`availableModels: "sonnet"`（型別錯誤）→ 視同未設＋警告；不 panic。
- AC-175-14：`availableModelsMatch: "bogus"` → 視為 `"prefix"`＋警告。
- AC-175-15：deny 全部命中後 Default 無可用模型 → 啟動失敗、明確錯誤（含清單與被拒者）、exit ≠ 0。
- AC-175-16（managed 存在但未設 enforce）：file 層 `availableModels: ["haiku"]`、`enforceAvailableModels: true`，Default 為 moda。managed 為 `{"cleanupPeriodDays":30}` → 送出 moda，恰一條忽略警告；managed 為 `{}` 或不存在 → 送出 haiku，沒有該警告。
- AC-175-17（subagent 模型優先序）：以 stub 核對子代理請求的 `model`：參數 A＋定義 B → A；只有定義 B → B；定義 `inherit` → 主會話模型；都沒有 → 主會話模型；參數 `inherit` → 錯誤且沒有送出子代理請求；由模型 B 的子代理再啟動未指定模型的子代理 → B。主會話後續請求的模型不變。
- AC-175-18（檢查實際模型）：清單不含定義的 `model` 時，未帶參數 → 依 FR-175-11 處理；帶清單內的參數 → 成功並使用該參數。
- AC-175-19（FR-175-17）：只設 `CLAUDE_CODE_SUBAGENT_MODEL=B`：`general-purpose` → 子代理請求為 B；定義 `model: C` → C；定義 `inherit` → 主會話模型；`Explore`、`Plan` → 主會話模型。主會話請求不變。B 不在 `availableModels` → 改用主會話模型。
- AC-175-20（FR-175-18）：另設 `_FORCE=1`：參數給 C、定義給 C 或 `inherit`、`Explore` 三種都送 B，且請求中的 `Agent` schema 沒有 `model`。對照：`_FORCE=0` 且定義 `model: C` → C。只設 `_FORCE=1` → 主會話模型。

# 開放問題（2026-12-05 PM 裁決，見 handoff/SA-172-175-pm-ruling.md）
- OQ-1【已裁決】：`deniedModels`／`availableModelsMatch`＝**managed-only**；`enforceAvailableModels`＝managed 存在時以 managed 為準、無 managed 則讀 file；`availableModels`＝**managed 設定時勝出**（file 同鍵忽略＋警告）。接受此偏離 ommd file-wins 的決定（政策鍵語意，對齊 CC）。
- OQ-2【已裁決】：`availableModels: []` 視同未設＋一條警告。接受。
- OQ-3【已裁決】：家族別名三態比對（字面／解析後／家族前綴）皆允許。接受。
- OQ-4【已裁決】：exact 模式 dated 例外（`claude-opus-4-5` 允許 `claude-opus-4-5-20251101`）**採用**（對齊 CC 原文）。
- OQ-5【已裁決】：不合規 `model.name`／`--model` → **啟動失敗 fail-closed**（REQ 現案），不採「警告後放行」。理由：治理鍵失效即失去意義；可修正設定恢復。（FR-175-08 已落地）
- OQ-6【已裁決】：enforce 的「首個可用」＝清單順序首個未被 deny 的條目；**不查 endpoint 可用性**。接受。
- OQ-7【已裁決】：REQ-174 連動確認——兩件同批 M3、同時派工；FR-174-13 ↔ FR-175-10 互相標註；僅收其一時兩份 REQ 均須註明相互依賴（本批兩件皆收錄）。
- OQ-8【已裁決，PM 2026-12-23】：照 CC。清單外的 subagent 模型不拒絕啟動，改用上層會話的模型，stderr 警告一次並指出原模型與替代模型。落點 FR-175-11 (a)、AC-175-11，由 D-166 實作。
- OQ-9【已裁決，PM 2026-12-23】：維持 ommd 現行行為。managed 只設 `enforceAvailableModels: true`、清單在 file 層時，ommd 以 file 層清單改道（docs/acceptance/SA-175.md #8a）；CC 在此情況沒有生效。登記為刻意差異，理由是結果較嚴格，且符合設定者的意圖。
- OQ-10【待 PM】：是否另提供 `OMMD_SUBAGENT_MODEL`／`_FORCE`。預設：比照 ommd 既有 `CLAUDE_CODE_*`／`OMMD_*` 慣例兩者都收，`OMMD_*` 優先。**PM 2026-12-31：照預設，FR-175-18 的變數名核准。**

# 相依
- REQ-013-model-selection.md（`--model` 與模型解析；本 REQ 對其加上政策閘門）
- REQ-029-model.md（`--fallback-model` 占位；與 REQ-174 同批）
- REQ-174-fallback-model-chain.md（FR-174-13 的落點；FR-175-11 交叉）
- REQ-011-config-layers.md（managed／file 層與 `merge_and_validate`；本 REQ 對三個鍵改採 managed 優先，見 OQ-1）
- REQ-153-permission-model.md（fail-closed 不變；本 REQ 不觸碰 decide()）
- REQ-011／BOOT-3-redo（`resolve_model_alias` 語意；FR-175-03 引用）

# 相關但不在本 REQ 範圍
- `modelOverrides`（Bedrock/Vertex/Foundry ID 映射）、`modelPicker`（/model 顯示排序與標籤）、`modelPricing`、`modelSettings`（per-model effort／auto-compact）、`maxEffortLevel`（effort 上限——ommd 無 effort 概念）
- Default 解析鏈改動（`enforceAvailableModels` 僅改「清單外 Default → 清單第一個」，不改 model.name→env→moda 順序）
- `/model` UI 過濾以外的 picker 強化（標籤、群組、排序）
- endpoint 可用性探測（FR-175-09 不驗證存在性）
- 組織層級的 Enterprise Admin Console／claude.ai 登入綁定（`enforceAvailableModels` 原文提及 Bedrock/Google 路徑，ommd 無此維度）

# 建議里程碑
**M3（PM 裁決 2026-12-05；與 REQ-174 同批派工、交叉驗收）**。理由：與 REQ-171/172/173/174 同批治理／可用性批次；純新增、未設鍵零行為變更；依賴 REQ-011／REQ-013（皆已落地）。不插 M2 佇列；排程時點由 Lead 決定。**裁決僅定里程碑與 OQ，不構成實作授權**；未經 Lead 排程不得派工。**REQ-175 與 REQ-174 必須同批派工（FR-175-10 ↔ FR-174-13）**。

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference「availableModels」「availableModelsMatch」「deniedModels」「enforceAvailableModels」四條（2026-12-05 讀取）、Restrict model selection 文件引用；ommd 現況：無清單鍵、`/model` 列出 endpoint 全量模型、`resolve_model_alias` 僅改寫別名、`merge_and_validate` 對純量為 file 勝出）。
- 2026-12-05：落地 PM 裁決（handoff/SA-172-175-pm-ruling.md）：OQ-1～OQ-7 全數裁決（managed-only 鍵／enforce managed 優先／availableModels managed 勝出、空陣列視同未設＋警告、家族別名三態、exact dated 例外採用、不合規 model.name fail-closed、first-available 不查 endpoint、與 REQ-174 同批同驗收）；里程碑 M3（PM 裁決，不插 M2）。
- 2026-12-05：落地 PM SA-177 OQ-3 裁決（handoff/SA-177-pm-ruling.md）：FR-175-06 加註 allow/deny/denylist 判定以使用者所選邏輯模型名為準（modelOverrides 映射前）；與 REQ-177 FR-177-07 互相標註，兩 REQ 同批派工、交叉驗收。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 5、6 項）：FR-175-02 定義「managed 層存在」；新增 FR-175-16、AC-175-16～18、來源五（CC 2.1.356 實測）、OQ-8、OQ-9。
- 2026-12-23：PM 採用 eaf3e91af，裁決 OQ-8、OQ-9；修訂 FR-175-11、AC-175-11。

> 2026-12-31（sa，SA-425）：新增 FR-175-17、18、AC-175-19、20、OQ-10。實測 CC 2.1.358：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-425/out/cc-2.1.358.txt`。ommd 現況：`crates/oh-my-moda-agent/src/tool/agent/child_model.rs:3` 的順序沒有環境變數這一層。

## CC 2.1.358 實測：managed 模型清單型別錯誤（sa 2027-01-01）

bwrap 內假的 managed 檔，`-p`，`docs/architecture/SA-165/`。型別錯誤一律**不中止啟動**，印「Managed settings contain invalid entries…」。

| 鍵 | 整欄型別錯 | 清單內非字串 |
|---|---|---|
| `availableModels` | 字串、數字、布林、物件、**`null`** → 當作空清單，只剩預設模型可用（fail-closed）；`[]` 同 | 忽略該項 |
| `deniedModels` | 字串、數字、布林、物件、`null` → **整欄忽略，不擋任何模型**（fail-open） | 忽略該項，其餘照擋 |

被限制的模型改用允許的模型並印「Model "x" is restricted by your organization's settings. Using … instead.」，exit 0。`deniedModels:["opus"]` 時預設模型改為 sonnet。目前暫定的中止啟動與 CC 不同，待 pm 裁決。

**PM 裁決（2027-01-01，取代上句）：** `availableModels` 型別錯誤或 `null` → 當空清單，只剩預設模型（照 CC）。**`[]` 也是只剩預設**，取代 FR-175-06「空陣列＝未設（＋警告，OQ-2）」。`deniedModels`：字串＝單項清單並警告；數字／布林／物件 → 啟動中止（比 CC 嚴，理由安全）；`null`＝未設。兩鍵清單內非字串忽略該項並警告。
- **「預設模型」定義（PM 2027-01-01）：** 只指 managed 設定指定的模型（managed `env.OMMD_MODEL`，或 managed `model.name`）；使用者、專案、命令列與啟動環境指定的不算，否則限制形同無效。ommd 沒有內建預設模型（moda 平台），managed 沒指定時啟動失敗，訊息指出是 `availableModels` 為空且 managed 未指定模型，解法是請管理者加入清單或指定模型。
- **只含保留字的清單**（例如 `["default"]`）與 `[]` 相同（D-414）。
