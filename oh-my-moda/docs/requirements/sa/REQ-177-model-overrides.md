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
- FR-177-07（與 availableModels 交叉）：allow/deny 判定（REQ-175）**以邏輯名（override 前）為準**——政策管的是「使用者選了什麼」，不管 provider 端命名。**PM 2026-12-05 OQ-3 裁決：維持 logical 判定**；與 REQ-175 互相標註（judged names 為 override 前字面值／解析後邏輯名），兩 REQ 同批派工、交叉驗收（FR-177-07 ↔ FR-175-10 同模式）。
- FR-177-08（零行為變更預設）：未設定 `modelOverrides` 時，`logical == wire`，所有現有路徑（含錯誤訊息、`validate_model_override`、`/model`）輸出與現行逐位元一致。既有測試全綠。
- FR-177-09（可見性）：`--debug` 或 verbose 啟用時，每次請求 log 一行 `model=<wire> (logical=<logical>)`；預設輸出不變。warning/notice 一律經 `warning_lines()`，不入 `--output-format json` 的 stdout。
- FR-177-10（不新增網路請求）：解析與映射純函式；唯一網路互動仍為既有的 `--model` 驗證與 `/model` 列舉；啟動路徑不因 overrides 增加請求。
- FR-177-11（層級）：`modelOverrides` 為 Any file 可定義；**effective 層級 managed 優先**——managed 層存在 `modelOverrides` 時，managed 整組勝出（file 同鍵忽略、不合併，`enforceAvailableModels` 同模式）；managed 未設時才讀 file 層。（PM 2026-12-05 OQ-1 裁決：managed 勝出；偏離 ommd 純量 file-wins 慣例屬刻意核准——modelOverrides 為模型路由／治理鍵，須與 managed fallbackModel、availableModels/deniedModels 一致，否則 managed 政策可被 file 層架空。）另：managed 文件／範例須明文標註「managed modelOverrides 可把任意模型名導向任意後端，等同程式碼注入路徑、僅限受信管理者設定」；若未來引入 policyHelper 類政策審核，overrides 須納入審核範圍。上述文件註記隨實作一併落地（PM 2026-12-05 OQ-5 裁決）。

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

# 開放問題（2026-12-05 PM 裁決，見 handoff/SA-177-pm-ruling.md；commit 1baee62）
- OQ-1【已裁決：managed 勝出】managed 層存在 `modelOverrides` 時，managed 整組勝出（file 同鍵忽略、不合併）；managed 未設時才讀 file 層（`enforceAvailableModels` 同模式）。接受偏離 ommd 純量 file-wins 慣例；理由：模型路由／治理鍵，須與 SA-174（fallbackModel managed 勝出）、SA-175（availableModels／deniedModels managed 優先）一致。FR-177-11 已改寫。
- OQ-2【已裁決：不探測】settings `model.name` 與 `ANTHROPIC_MODEL` 解析後之 wire ID 維持**不**向 `/v1/models` 探測；僅 `--model` 路徑驗證（現行行為不變）。理由：每次啟動多一次網路往返、離線啟動劣化；settings 路徑 fail-fast 非本 REQ 目標；mapping 錯誤會於首次請求以 API 錯誤顯現（訊息含 wire ID，可診斷）。本 REQ 維持建議案；FR-177-02／FR-177-04 不變。
- OQ-3【已裁決：logical 判定】REQ-175 的 allow/deny/denylist 以使用者所選的邏輯模型名判定（override 前），不因 wire 映射改變政策語意；wire 名僅供實際 HTTP 請求與 `/model` 顯示。理由：政策管「使用者選了什麼」，與 provider 命名解耦；與 SA-175 三態比對（字面／解析後／家族前綴）對 logical 名操作一致；防止以 overrides 繞過 allowlist 或誤殺（override 後 deny 名單意外命中 wire 名）。FR-177-07 已維持並加註；兩 REQ 實作時互相標註（同 FR-174-13↔FR-175-10 模式）。
- OQ-4【已裁決：採提案格式】`/model` 顯示 `<name>  (→ <wire>)`（名稱＋兩空格＋箭號），override 條目附註；`value ∉ endpoint 清單` 者以警告行標示、不列為可選。與 AC-177-05／AC-177-06 一致。
- OQ-5【已裁決：接受記錄並升格為實作備註】因 OQ-1 裁決 managed 可勝出，managed 層一旦設定 `modelOverrides`，即可把任意模型名導向任意後端，等同程式碼注入路徑。要求：(i) managed settings 文件／範例須明文標註此風險與「僅限受信管理者設定」；(ii) 未來若引入 policyHelper 類政策審核，overrides 納入審核範圍。本 REQ 不實作 (i)/(ii) 的程式碼；(i) 的文件註記隨實作一併落地（見 FR-177-11）。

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
**M3（PM 裁決 2026-12-05；與 REQ-174／REQ-175 同批派工，降 `anthropic.rs` 衝突；交叉驗收 FR-177-06↔FR-174 chain；FR-177-07↔FR-175）**。理由：同屬模型路由批次；純新增、未設定零行為變更；依賴 REQ-011／REQ-013 皆已落地。**未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。**

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference「modelOverrides」條目（2026-12-05 讀取）；ommd 現況：`validate_model_override` 對 endpoint `/v1/models` 原樣比對；`AnthropicModel` 兩個 `"model"` 站點（messages／count_tokens）；無任何 wire 映射機制）。
- 2026-12-05：落地 PM 裁決（handoff/SA-177-pm-ruling.md，commit 1baee62）：OQ-1 managed 勝出（FR-177-11 改寫，偏離 file-wins 已核准，與 SA-174／SA-175 一致）；OQ-2 不探測；OQ-3 logical 判定（FR-177-07 加註、與 FR-175 互註）；OQ-4 採提案顯示格式；OQ-5 記錄並升格為實作備註（managed 文件明文標註＋未來 policyHelper 審核範圍）；里程碑 M3 確認（與 SA-174／SA-175 同批，交叉驗收）。
