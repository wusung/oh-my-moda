# 功能說明

Claude Code 提供 `modelOverrides`：把模型 ID 映射到 provider 專用的模型 ID，讓同一套設定在不同部署（Bedrock / Agent Platform / Foundry / 自建 gateway）下指向各自正確的後端名稱。ommd 以 moda 為後端，同一問題同樣存在：moda gateway 暴露的模型 ID 可能與 Anthropic 官方 ID 不同（或同一模型在不同 gateway 上命名不同），目前 ommd 沒有任何 id remapping 機制——`--model`、`settings model.name`、`ANTHROPIC_MODEL`、`/model` 全部以字面值直接送出。

本 REQ 規格化 `modelOverrides`：在 **HTTP 請求建立時** 把「邏輯模型名」映射為「線上模型 ID（wire ID）」，使用者可見名稱保持邏輯名不變。

ommd 現況（2026-12-05 實測）：

- `crates/oh-my-moda-cli/src/main.rs`：`build_model()` 直接以 `settings.model_name()`（或 `--model`）建立 `AnthropicModel`；`validate_model_override()` 對 `--model` 做啟動前 fail-fast：向 `{endpoint}/v1/models` 取清單，要求 requested name **原樣命中**，否則 exit 1 並列出可用模型；`/model`（~`main.rs:2279`）僅接受 endpoint 清單中的精確名稱，其餘拒絕。
- `crates/oh-my-moda-model/src/anthropic.rs`：`"model": self.model,` 出現在兩個請求 body（messages 請求與 count_tokens；實測 `anthropic.rs:315` 與 `:415`）——覆寫必須兩處一致生效，否則 countTokens 與實際請求會打到不同模型。
- `resolve_model_alias()`（settings.rs）：僅改寫 `opus`/`sonnet`/`haiku` 三個裸別名；不處理 gateway 命名。
- `list_models()` 已存在（`GET /v1/models`）。
- 無任何 `modelOverrides` 解析；未知 settings 頂層鍵被靜默丟棄。

# Claude Code 行為（來源）

來源（settings 參考，`modelOverrides` 條目），逐字原文：

> modelOverrides — Map Anthropic model IDs to provider-specific model IDs, such as Amazon Bedrock inference profile ARNs. Each model picker entry then uses its mapped value when calling the provider API. Administrators use this on Amazon Bedrock, Google Cloud’s Agent Platform, and Microsoft Foundry to route each model version to a specific inference profile, version name, or deployment for governance, cost allocation, or regional routing.
>
> Scope: Any file
>
> Type: object mapping model ID to provider model ID
>
> Default: unset
>
> This example routes every call for Opus 4.6 to the named Bedrock inference profile:
> settings.json
> { "modelOverrides": { "claude-opus-4-6": "arn:aws:bedrock:us-east-1:123456789012:inference-profile/example" } }
>
> See Override model IDs per version.

【來源: https://code.claude.com/docs/en/settings（settings reference → modelOverrides，2026-12-05 讀取）】

備註：CC 文件另在「Restrict model selection」與 Bedrock/Vertex/Foundry 部署文件中說明 override 與 picker／allowlist 的互動；該細節本來源未涵蓋，相關交互改採保守規格（見 FR-177-05、FR-177-06、OQ-3）。

# 使用者故事

作為以 moda gateway 部署 ommd 的管理者，我希望使用者仍可用標準模型名（如 `claude-opus-5`）下指令，而實際送往 gateway 的是本部署註冊的模型 ID（例如 `moda/opus-5-2026`），而不必改使用者的 muscle memory、文件與腳本；同時 mapping 錯誤要能在啟動／切換時發現，而不是每個請求都 404。

# 功能需求 (FR)

- FR-177-01（鍵與型別）：settings 新增 `modelOverrides`（object，string→string；key＝邏輯模型名，value＝wire model ID）。flatten 未知鍵維持靜默丟棄的既有行為，本鍵例外：需真正解析。值型別錯誤的個別條目（非字串 key／value、空字串 key 或 value）→ 略過該條目＋一條 stderr 警告（單行、含 key 名，不含其他內容），其餘條目正常生效；整個值非 object → 視為未設＋一條警告。不 panic、不 fail-closed。
- FR-177-02（解析順序）：模型名解析鏈改為：CLI `--model`／`settings model.name`／`ANTHROPIC_MODEL` → `resolve_model_alias()`（`opus`/`sonnet`/`haiku` → env 或字面值）→ **`modelOverrides` 映射（命中則替換，未命中原樣）** → 送進 `AnthropicModel`。wire 替換發生在每次請求建立時（兩個 `"model"` 站點同一入口收攏，見 FR-177-03）。
- FR-177-03（單一替換點）：`AnthropicModel` 內部改為持有 `logical_model`（顯示用）與 `wire_model`（請求用）；`messages` 與 `count_tokens` 兩處請求 body 一律送 `wire_model`。任何其他送出模型名的站點（fallback chain、compaction 請求、fast mode 若實作）同一路徑。
- FR-177-04（`--model` 驗證）：`validate_model_override` 對 `--model X`：先跑 FR-177-02 解析，改用**解析後 wire ID** 向 `/v1/models` 驗證；失敗訊息列出可用清單時，除 endpoint 回傳原樣外，若 `X` 命中 override 鍵，附一行 `note: '<X>' is overridden to '<wire>' by modelOverrides`。`--model` 本身未命中 override 時行為與現行一致。
- FR-177-05（`/model`）：
  (a) 無參數清單：endpoint 回傳的模型原樣列出；另外列出 overrides 中「value ∈ endpoint 清單」的 key，標記為 `<key>  (→ <wire>)`；`value ∉ endpoint 清單` 的 key 以警告行標示（不假裝可選）。
  (b) `/model <name>`：`name` 命中 endpoint 清單 → 照舊；`name` 命中 overrides 且 value 在清單 → 允許切換（顯示 `<name> (→ <wire>)`）；兩處都不命中 → 現行錯誤訊息加一句 `(no override matches either)`。
- FR-177-06（與 fallbackModel 交叉）：REQ-174 chain 每個條目各自走 FR-177-02 解析；override 不存在的條目原樣使用；解析失敗不改變鏈的長度語意。
- FR-177-07（與 availableModels 交叉）：allow/deny 判定（REQ-175）**以邏輯名（override 前）為準**——政策管的是「使用者選了什麼」，不管 provider 端命名；見 OQ-3。
- FR-177-08（零行為變更預設）：未設定 `modelOverrides` 時，`logical == wire`，所有現有路徑（含錯誤訊息、`validate_model_override`、`/model`）輸出與現行逐位元一致。既有測試全綠。
- FR-177-09（可見性）：`--debug` 或 verbose 啟用時，每次請求 log 一行 `model=<wire> (logical=<logical>)`；預設輸出不變。warning/notice 一律經 `warning_lines()`，不入 `--output-format json` 的 stdout。
- FR-177-10（不新增網路請求）：解析與映射純函式；唯一網路互動仍為既有的 `--model` 驗證與 `/model` 列舉；啟動路徑不因 overrides 增加請求。
- FR-177-11（層級）：`modelOverrides` 為 Any file；依 ommd 純量慣例 file 層勝出（managed 不覆寫 file 同鍵）。偏離 CC 的 managed 語意見 OQ-1。

# 非功能需求
- NFR-177-01：映射解析 O(鏈長)，無 I/O、無配置外依賴。
- NFR-177-02：map 大小上限防呆：超過 256 條目 → 忽略超出部分＋一條警告（防設定誤貼巨大物件）。
- NFR-177-03：wire 與 logical 皆不寫入任何日誌以外的新位置；不新增磁碟持久化。
- NFR-177-04：錯誤訊息中出現的 override 映射不含任何憑證（映射只含模型名）。

# 驗收條件（可測試）
- AC-177-01：settings `modelOverrides: {"claude-opus-5": "moda/opus-5-2026"}`＋`--model claude-opus-5` → 啟動驗證查詢 `moda/opus-5-2026`（mock HTTP 可斷言請求路徑與對 `/v1/models` 的查詢參數／body 無額外欄位）；實際 messages 請求 body 的 `model` 值為 `moda/opus-5-2026`。
- AC-177-02：未設 `modelOverrides` → 全路徑與現行一致（既有測試零修改通過）。
- AC-177-03：override 指向不存在的模型 → `--model` 啟動 fail-fast，錯誤訊息含 logical 與 wire 兩個名稱與 `/v1/models` 清單。
- AC-177-04：`message-count`（count_tokens）請求與 messages 請求 body `model` 值相同（同一 wire ID）。
- AC-177-05：`/model claude-opus-5`（`claude-opus-5` ∉ endpoint list、`moda/opus-5-2026` ∈ list）→ 切換成功，狀態列顯示 `claude-opus-5 (→ moda/opus-5-2026)`。
- AC-177-06：`/model` 無參數 → 輸出含 `moda/opus-5-2026`（原列）與 `claude-opus-5  (→ moda/opus-5-2026)`（override 條目）。
- AC-177-07：`modelOverrides: {"x": 123}`（非字串 value）→ 警告一條、該條目略過、其餘正常、啟動成功。
- AC-177-08：`modelOverrides: "not-an-object"` → 警告一條、視為未設、啟動成功。
- AC-177-09：與 REQ-174 併用：chain=`["a","b"]`、overrides `{"a":"x","b":"y"}`、a 失敗 → 請求先送 `x` 後 `y`。
- AC-177-10：與 REQ-175 併用：allowlist=`["a"]`、overrides `{"a":"x"}` → `a` 允許（以 logical 判定）；chain 中 `b` 被 allowlist 拒絕、不會因 override 而復活。
- AC-177-11：alias 鏈：`--model opus`＋`ANTHROPIC_DEFAULT_OPUS_MODEL=claude-opus-5`＋overrides `{"claude-opus-5":"moda/opus-5"}` → wire 為 `moda/opus-5`。
- AC-177-12：`--debug` 啟動 log 含 `model=moda/opus-5 (logical=claude-opus-5)`（或等價單行）；非 debug 模式無此行；`--output-format json` stdout 無 override 相關污染。

# 開放問題（待確認，不自行決定）
- OQ-1（層級）：CC 為 Any file；ommd 現行純量 file 勝出。本 REQ 沿用 ommd 慣例（file 勝出、managed 不覆寫），或應對 overrides 採 managed 勝出（政策語意，如 REQ-175 之 OQ-1）？請 PM 裁決。
- OQ-2（fail-fast 範圍）：`--model` 驗證改查 wire ID 後，settings `model.name` 與 `ANTHROPIC_MODEL` 解析出的值是否也要啟動時向 `/v1/models` 探測？現行 behavior 是 settings 路徑不驗證（僅 `--model` 驗證）；本 REQ 建議維持不探測（避免每次啟動多一次網路往返），PM 確認。
- OQ-3（allowlist 判定基準）：REQ-175 的 allow/deny 以 logical（override 前）判定（本 REQ 假設）；亦可改為以 wire 判定（政策管實際後端）。PM 裁決，影響兩 REQ 交叉實作。
- OQ-4（`/model` 顯示格式）：`claude-opus-5  (→ moda/opus-5-2026)` 為本 REQ 假設格式；若 PM 希望沿用現有純名稱列表，改為僅 `claude-opus-5`（備註欄省略）亦可，不影響語意。
- OQ-5（managed 層注入 overrides 的安全意涵）：若未來 managed 層開放 overrides（OQ-1 裁決方向），managed 可把任意名稱導向任意後端；屆時需在 managed 文件註明「managed overrides 等同程式碼注入路徑」，並可能需要併入 `policyHelper` 審核。僅記錄，不在本 REQ 範圍。

# 相依
- REQ-013-model-selection.md（`--model` 與模型解析主線）
- REQ-174-fallback-model-chain.md（chain 各條目走同一 wire 解析，FR-177-06）
- REQ-175-model-allowlist.md（allow/deny 判定基準，FR-177-07／OQ-3）
- REQ-011-config-layers.md（settings 載入；本 REQ 新增已知鍵 `modelOverrides`）
- REQ-016-debug.md（FR-177-09 的 debug 輸出通道）

# 相關但不在本 REQ 範圍
- `modelPicker`（/model 的排序與自訂標籤；User/Managed）與 `modelSettings`／per-model effort、auto-compact 視窗
- `modelPricing`（組織內合約價回報）
- `modelOverrides` 之外的任何 provider 路由（Bedrock/Agent Platform/Foundry 專用設定、`apiProvider`）
- 於 runtime 熱更新 overrides（settings 變更仍需重啟，與現行一致）

# 建議里程碑
**M3（建議；待 PM 裁決）**。理由：與 REQ-174／REQ-175 同屬模型路由批次，可併批實作降低 `anthropic.rs` 衝突；純新增、未設定零行為變更；依賴皆已落地。**未經 PM 登錄與 Lead 排程，不得派工；本 REQ 僅為規格，不構成實作授權。**

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference「modelOverrides」條目（2026-12-05 讀取）；ommd 現況：`validate_model_override` 對 endpoint `/v1/models` 原樣比對；`AnthropicModel` 兩個 `"model"` 站點（messages／count_tokens）；無任何 wire 映射機制）。
