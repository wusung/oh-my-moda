# 功能說明

Claude Code 提供 settings 鍵 `fallbackModel`：當主模型過載、不可用或回傳其他不可重試的伺服器錯誤時，依序改用備援模型鏈（fallback model chain），「本 turn 內」改用備援模型，下一則訊息回到主模型。此鍵為 fallback 機制的持久化（settings）形式；一次性覆寫由 `--fallback-model`（逗號分隔）提供，優先於 settings。

這是可用性與成本政策的雙重旋鈕（組織可指定「主模型掛了就用哪兩個備援」，使用者無需逐次介入），也是 ommd 目前完全缺漏的一塊：ommd 在任何錯誤下都既不重試也不切換模型，主模型一旦 529／不可用，turn 直接失敗。

ommd 現況（2026-12-05 實測）：
- 無 `fallbackModel` settings 鍵、無 `--fallback-model` CLI 旗標。REQ-029 僅為占位規格（規定輸出 "Placeholder not implemented."），未實作且內容品質不具實作指引性；本 REQ 實質取代其 fallback 部分（見「相關但不在本 REQ 範圍」）。
- HTTP 層（`crates/oh-my-moda-model/src/anthropic.rs`）：非 2xx 一律 `Err(anyhow!("model endpoint {} returned HTTP {}: {}"))`；無 status 分類、無重試、無 529/503 特判；`/v1/models` 同理。
- agent 迴圈（`crates/oh-my-moda-agent/src/loop_.rs:651/654`）對 `generate`／`generate_with_events` 的錯誤直接 `?` 上抛，turn 中止；無任何 fallback 路徑。
- subagent（`subagent.rs`）與 plugin（`plugin.rs`）同樣直接走 `Model` trait，無備援。
- 模型僅於啟動時解析一次（`Settings::model_name()`：`model.name` → `ANTHROPIC_MODEL` env → `"moda"`；`settings.rs`），turn 中不變。
- settings 合併（`merge_and_validate`）：managed 層僅拼接 `allow`/`deny`/`ask` 至 file 層之前，其餘純量一律 file 層勝出（managed 僅在無 file 層時生效）；規則以外的陣列（如本鍵）目前無合併語意——本 REQ 將其定義為**整體取代**。
- `"default"` 別名展開需引用 `model_name()` 解析結果（見 FR-174-05）。

本 REQ 規格化：settings 鍵 `fallbackModel`、鏈的解析與去重、觸發條件（哪些錯誤觸發、哪些不觸發）、turn 範圍的切換語意、通知格式、CLI 旗標覆寫、以及 ommd 特有的限制與偏離。

# Claude Code 行為（來源）

來源一（settings 參考，`fallbackModel` 條目），逐字原文：

> fallbackModel — Name backup models for Claude Code to try, in order, when your primary model is overloaded or unavailable. Claude Code switches to the next available model in the chain for the rest of the turn and shows a notice. Without a chain, Claude Code retries the same model and then surfaces the server's error, and you retry or switch models yourself.
>
> A switch means one turn with a cold prompt cache on the fallback model; your next message tries the primary model first again.
>
> Scope: Any file
>
> Type: array of model aliases or IDs; `"default"` expands to the default model
>
> Default: unset, so a failed request isn't retried on another model
>
> Per-session overrides: `--fallback-model` takes precedence over this key for one session
>
> settings.json
> { "fallbackModel": ["claude-sonnet-5", "claude-haiku-5-5"] }
>
> Unlike most array settings, this key doesn't merge across settings files: the highest-precedence file that defines it supplies the whole chain. If your project file sets ["claude-sonnet-5"] and your user file sets ["claude-haiku-4-5"], the chain is ["claude-sonnet-5"] only. Claude Code keeps at most three distinct allowed models from the list and ignores the rest. See Fallback model chains.

【來源: https://code.claude.com/docs/en/settings（settings reference → fallbackModel，2026-12-05 讀取）】

來源二（model-config 文件，「Fallback model chains」一節），逐字原文：

> When the primary model is overloaded, unavailable, or returns another non-retryable server error, Claude Code can switch to a fallback model instead of failing the request. Authentication, billing, rate-limit, request-size, and transport errors, and a denial by your organization's policy check, never trigger a switch; those follow their normal retry and error handling. It does switch when Amazon Bedrock or Google Cloud's Agent Platform refuses a model your account can't invoke, which Claude Code treats as the model being unavailable rather than as an authentication error.
>
> Configure one or more fallback models and Claude Code tries them in order, showing a notice when it switches. The switch lasts for the current turn only, so your next message tries the primary model first again. Claude Code caps chains at three models after duplicate removal and ignores extra entries.
>
> Set a chain for one session with the `--fallback-model` flag, which accepts a comma-separated list:
>
> ```bash
> claude --fallback-model sonnet,haiku
> ```
>
> To persist a chain across sessions, set `fallbackModel` in settings as an array:
>
> ```json
> {
>   "fallbackModel": ["claude-sonnet-5", "claude-haiku-5-5"]
> }
> ```
>
> The `--fallback-model` flag takes precedence over the `fallbackModel` setting. Each entry accepts a model name or alias, and `"default"` expands to the default model.
>
> Claude Code doesn't confirm the chain at startup and `/status` doesn't display it. The notice shown when a switch happens is the first visible sign that a fallback is configured.
>
> #### Which entries Claude Code tries
>
> When a request fails over, Claude Code tries each entry in order until one accepts it. An entry that can't be reached either, such as a retired model pinned in settings, fails over to the next one the same way. Claude Code leaves an entry out in these cases:
>
> * **Outside the allowlist**: Claude Code drops any entry not permitted by `availableModels` when it reads the chain.
> * **Smaller context window during compaction**: the chain also covers compaction, but Claude Code won't fall back to a model with a smaller context window than the primary's, since summarizing there would cut off part of the conversation first. If every fallback is smaller, compaction shows the original error and you can retry.
> * **Not supported in auto mode**: in auto mode, and in plan mode while the classifier reviews commands, Claude Code skips models that auto mode doesn't support. Include a supported model if you use either mode.
>
> Claude Code also applies the chain to subagents. When a subagent's request fails over, Claude Code tries your configured fallback models in order, and the subagent continues on the model that accepts the request. Your session's model is unchanged. Before v2.1.247, a failure the chain covers ended the subagent instead.

【來源: https://code.claude.com/docs/en/model-config（Fallback model chains，2026-12-05 讀取）】

來源三（settings precedence 表，fallbackModel 歸屬「Values taken whole」語意家族：整體取自設定該鍵的最高優先來源、不合併低來源）：fallbackModel 明確標示「doesn't merge across settings files: the highest-precedence file that defines it supplies the whole chain」（見來源一原文），本 REQ 依此規格化，不採 ommd 規則陣列的「拼接」語意。

【來源: https://code.claude.com/docs/en/settings（settings reference → precedence，2026-12-05 讀取）】

# 使用者故事

作為一個依賴 ommd 跑長任務的開發者（或以 managed settings 為團隊設定政策的管理者），我希望：當主模型（如 `moda` 後端上的某模型）過載或暫時不可用時，ommd 能自動改用我預先指定的備援模型繼續完成這一輪，而不會整個 turn 直接報錯、丟失上下文；且下一輪自動回到主模型；且我能在 stderr 看到「已切換到哪個模型、為什麼」的通知；且這一切在 `-p`（非互動）模式下也成立，讓 CI 不因單次 529 而整個失敗。

# 功能需求 (FR)

- FR-174-01（鍵與型別）：ommd settings 新增頂層鍵 `fallbackModel`，型別為字串陣列（模型 ID 或別名）；缺席＝未設。非陣列值（字串、物件、數字）視為未設並輸出一條 stderr 警告（`warning: fallbackModel ignored: expected array of strings`），不得 panic。
- FR-174-02（鏈解析、去重與上限）：解析時（a）移除空字串與非字串條目並各發一條 stderr 警告；（b）依序去重（首次出現者保留）；（c）去重後取前 **3** 條，其餘忽略並發一條 stderr 警告（`warning: fallbackModel: N entries ignored (max 3)`）；（d）全部無效 → 視同未設。解析在啟動時完成一次，結果快取於 runtime。
- FR-174-03（`"default"` 展開）：條目 `"default"`（大小寫敏感，完全符合才算）展開為 `Settings::model_name()` 的解析結果（primary 模型名）。若 primary 即 chain 中之 `"default"`，該條目等同重試 primary，無實效但合法。
- FR-174-04（層序與整體取代）：`fallbackModel` **不拼接**；由「設定該鍵的層」整體提供整條鏈。ommd 層序沿用現行兩層結構，惟本鍵依 PM 2026-12-05 OQ-1 裁決：**managed 層設定時 managed 勝出**（理由＝備援鏈屬可用性／成本政策，對齊 CC「highest-precedence source supplies the whole chain」；偏離 ommd 純量 file-wins 慣例，裁決已接受）；managed 未設時 file 層生效。同一層內僅單一來源（ommd 無跨檔合併），無層內衝突。
- FR-174-05（CLI 覆寫）：`--fallback-model <a,b,c>`（逗號分隔字串）解析規則與 FR-174-02 相同，效力**覆寫** settings `fallbackModel`（僅限本次 session），對齊 CC「--fallback-model takes precedence over this key for one session」。空值或全無效 → 視同未指定（fall back 至 settings）。
- FR-174-06（觸發條件——可觸發）：僅下列錯誤觸發 fallback：**HTTP 5xx 全部**（含 529 overloaded、503、501、505 等一切 5xx；PM 2026-12-05 OQ-3(b) 裁決：不排除任何 5xx）。觸發時依鏈順序逐一下一個模型重送**同一請求**（同一 messages/tools payload，僅替換 `model` 欄位）。Bedrock／Vertex／Agent Platform「未授權拒絕」不在 ommd 路由中，不納入本 REQ（PM 2026-12-05 OQ-3(c) 裁決；保留條款）。
- FR-174-07（觸發條件——不觸發）：以下一律**不**觸發 fallback（PM 2026-12-05 OQ-3 裁決）：(a) 401／403（認證／授權）；(b) 402／其他計費相關；(c) 429（rate limit）；(d) 400 及其他 4xx（含 404 not_found_error、request-size／schema 錯誤——其他 4xx 均不觸發）；(e) transport 層錯誤（連線失敗、DNS、逾時、TLS）——依 CC「transport errors never trigger a switch」；(f) 200 回應但 JSON 解析失敗（視為 server 錯誤但不觸發 fallback，避免對確定性壞回應重複計費）；(g) policy／組織檢查拒絕。以上照既有錯誤路徑回報。
- FR-174-08（每 turn 範圍）：fallback 僅在**當前 turn** 生效。turn 結束後，下一 turn 的請求先以 primary 發出；primary 再次失敗才再次走鏈。不得將 fallback 模型「黏住」成新的 session 預設。
- FR-174-09（鏈耗盡）：鏈上所有條目皆失敗 → 本 turn 失敗，錯誤訊息須列出主模型與所有已嘗試的備援模型及各自的 HTTP status／錯誤類別（不含 body 內容，避免洩漏）；exit code 與現行錯誤路徑一致。
- FR-174-10（通知）：每次實際切換時輸出**單行**機讀通知至 stderr（互動與 `-p` 皆有）：`notice: model-fallback from=<primary> to=<chosen> reason=http_<status>`；無 ANSI；不得含 API key／endpoint 憑證片段；由既有 `warning_lines()` 管道輸出；每次切換至多一行；`--output-format json` 的 stdout 不得受污染。
- FR-174-11（subagent）：subagent（`subagent.rs`）使用與主 session 相同的模型解析與 fallback 鏈；subagent 觸發 fallback 不改變主 session 的 primary；subagent 的 notice 同樣輸出至 stderr。
- FR-174-12（compaction 邊界）：ommd 現無依模型 context window 觸發的 compaction 模型選擇；本 REQ 不實作「較小 context 模型不得用於 compaction」規則。若未來實作 compaction，該邏輯不得選用 context window 小於 primary 的 chain 條目（保留條款，非本 REQ 驗收項）。
- FR-174-13（availableModels 前向相容）：ommd 現無模型 allowlist；若未來引入 `availableModels`，chain 解析時須先剔除不在 allowlist 的條目（對齊 CC "drops any entry not permitted by availableModels when it reads the chain"）。現行無此檢查，不實作。**PM 2026-12-05 OQ-7 裁決：本條由 REQ-175／FR-175-10 承接落地；兩 REQ 同批派工並交叉驗收（FR-174-13 ↔ FR-175-10）。**
- FR-174-14（零副作用與向後相容）：未設 `fallbackModel` 且未給 `--fallback-model` 時，請求次數、錯誤路徑、輸出與現行逐位元一致；不啟動任何背景 probe、不對 settings 做寫入、不對鏈上模型發送驗證請求（鏈在首次真正需要時才使用；此為 CC 行為：不於啟動時確認）。
- FR-174-15（決定性）：相同 settings ＋ 相同請求序列 → 相同的切換序列與通知；無隨機、無時間相依（除 HTTP 結果本身）。
- FR-174-16（不新增重試政策）：本 REQ 不改變「無 chain 時」的既有錯誤行為（現行：不重試、直接上報）。CC 在無 chain 時會重試同一模型後才報錯——是否對齊列為 OQ-7，本 REQ 不含。

# 非功能需求
- NFR-174-01：未配置 fallback 時零額外網路請求（FR-174-14；以 mock transport 計數驗證）。
- NFR-174-02：fallback 增加的單次 turn 延遲僅為實際失敗請求的往返時間 × 鏈長；無額外 sleep／backoff（重試政策不在本 REQ）。
- NFR-174-03：chain 解析 O(n)，n≤輸入長度；重複偵測用 HashSet。
- NFR-174-04：通知行（FR-174-10）不得包含任何機密；`rg -e 'sk-|api[_-]?key|token|Authorization'` 無匹配。
- NFR-174-05：向後相容：`cargo test --workspace` 全數通過；未設鍵時輸出無差異。

# 驗收條件（可測試）
- AC-174-01（基本切換）：mock server 對 primary 回 529、對 `chain[0]` 回 200 → turn 成功；stderr 含 `notice: model-fallback from=<primary> to=<chain0> reason=http_529`；mock 收到的請求依序為 primary → chain0。
- AC-174-02（依序嘗試）：chain[0] 亦回 529、chain[1] 回 200 → 請求序列 primary→chain0→chain1；通知僅一行（from=primary to=chain1）。
- AC-174-03（鏈耗盡）：chain 全部 5xx → turn 失敗；錯誤訊息列出 primary 與所有 chain 條目及各自 status；無 panic；exit code 非 0。
- AC-174-04（auth 不觸發）：primary 回 401 → 直接失敗，**不**嘗試 chain（mock 計數 chain 收到 0 請求）。
- AC-174-05（rate-limit 不觸發）：primary 回 429 → 直接失敗，chain 收到 0 請求。
- AC-174-06（transport 不觸發）：連線拒絕（mock 關閉埠）→ 直接失敗，chain 收到 0 請求。
- AC-174-07（未配置 = 現行）：未設 `fallbackModel`、無旗標 → 與現行行為一致（mock 計數：僅 1 次請求；stderr 無 `model-fallback`）。
- AC-174-08（去重與上限）：`["a","a","b","c","d"]` → 實際使用 ["a","b","c"]（d 被忽略且 stderr 有警告）；`["x"]` 重複 4 次 → 視為 ["x"]。
- AC-174-09（"default" 展開）：`["default"]` 且 `model_name()` 解析為 `moda` → fallback 目標為 `moda`（＝primary；驗證展開而非字面 "default"）。
- AC-174-10（CLI 覆寫）：settings 設 `["s1"]`，`--fallback-model s2,s3` → chain 為 [s2,s3]；stderr 無 s1。
- AC-174-11（turn 範圍）：第 1 turn primary 529 → fallback 成功；第 2 turn 的請求以 primary 發出（mock 斷言）。
- AC-174-12（通知與 stdout 隔離）：`--output-format json -p` 執行，stdout 為合法 JSON 且不含 `model-fallback`；通知僅見於 stderr；`rg` 檢查無機密樣式字串。
- AC-174-13（層序）：managed 與 file 同設 `fallbackModel` → managed 勝出（PM 2026-12-05 OQ-1 裁決）；僅設一層 → 該層生效。
- AC-174-14（無效條目）：`[123, "", "ok-model"]` → 忽略前兩項並警告，chain=["ok-model"]；全部無效（`[123]`）→ 視同未設且有警告。
- AC-174-15（subagent）：subagent 呼叫遇 529 → subagent 以 chain 重試成功；主 session 後續 turn 仍以 primary 發出。
- AC-174-16（整體取代非合併）：file 設 `["a"]`、managed 設 `["b","c"]` → 生效鏈為 ["b","c"]，無 a（managed 勝出，PM 2026-12-05 OQ-1 裁決）。

# 開放問題（2026-12-05 PM 裁決，見 handoff/SA-172-175-pm-ruling.md）
- OQ-1【已裁決】：**managed 勝出**（fallback 鏈屬可用性／成本政策，對齊 CC「highest-precedence source supplies the whole chain」）；AC-174-13／16 依 managed 勝出版本驗收。偏離 ommd 純量 file-wins 經 PM 接受。
- OQ-2【已裁決】：`--fallback-model` **併入本 REQ**（FR-174-05）。
- OQ-3【已裁決】：(a) 429 不觸發；(b) 5xx 一律可觸發（不排除 501/505）；(c) Bedrock／Vertex／Agent Platform「未授權拒絕」不納入（ommd 無該路由，保留條款）；(d) 200＋JSON parse fail 不觸發；401／403／402／其他 4xx／transport 錯誤均不觸發。（FR-174-06／FR-174-07 已落地）
- OQ-4【已裁決】：接受——忽略＋單條警告＋去重＋上限 3（fail-visible，非 fail-closed）。
- OQ-5【已裁決】：stream-json `model_fallback` 事件**不納入**本 REQ；僅硬性要求 stderr 單行通知（FR-174-10）。如需結構化事件另立 REQ。lead 裁決欄位格式細節。
- OQ-6【已裁決】：subagent 適用同一鏈（FR-174-11）；是否共用 Model 實例由 Lead 於實作面確認。
- OQ-7【已裁決】：無 chain 重試（同模型重試）**不納入**本 REQ，另案評估。
- OQ-8【已裁決】：`"default"` 展開為 `Settings::model_name()` 解析結果，接受（FR-174-03）。
- OQ-9【已裁決·確認】：REQ-029 的 `--fallback-model` 占位由本 REQ 取代；SA 於 REQ-029 檔首加註「fallback 部分由 REQ-174 取代」（僅文件標註，不改程式）。（REQ-029 已加註，見其檔首）

# 相依
- REQ-013-model-selection.md（`--model` 與模型解析；fallback 的 primary 來源）
- REQ-029-model.md（`--fallback-model` 占位規格；本 REQ 實質取代其 fallback 部分，見 OQ-9）
- REQ-011-config-layers.md（managed／file 層與合併語意；本 REQ 對 `fallbackModel` 採整體取代）
- REQ-153-permission-model.md（不涉及權限決策；列此僅為邊界聲明：fallback 不影響 decide()）
- REQ-171-denial-surfacing.md（通知格式先例：單行、`warning_lines()`、無機密、不進 stdout JSON）

# 相關但不在本 REQ 範圍
- 無 chain 時重試同一模型（OQ-7；另案）
- `availableModels` allowlist（ommd 無；FR-174-13 前向保留）
- `enforceAvailableModels`、Default model 的強制 pin（另案）
- compaction 模型選擇與 context window 比較（FR-174-12 保留條款）
- auto mode 專屬 chain 規則、plan mode classifier 跳過規則（ommd 無分類器）
- Bedrock / Vertex / Agent Platform 供應商差異化（ommd 無此維度；CC「平台拒絕=視為不可用」語意僅記錄，OQ-3c）
- `fastMode`／`fastModePerSessionOptIn`（另案，settings 亦存在）
- REQ-029 的 `--model` 與其餘占位條目（不受影響）
- 啟動時對 chain 做可達性探測（CC 明示不做；本 REQ 同）

# 建議里程碑
**M3（PM 裁決 2026-12-05；與 REQ-175 同批派工、交叉驗收）**。理由：與 REQ-171/172/173 同批可用性／硬化批次；純新增、未配置時零行為變更、無破壞性；依賴 REQ-011/013（皆已落地）。不插 M2 佇列；排程時點由 Lead 決定。**裁決僅定里程碑與 OQ，不構成實作授權**；未經 Lead 排程不得派工。**REQ-174 與 REQ-175 必須同批派工（FR-174-13 ↔ FR-175-10）**。

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference「fallbackModel」條目與 precedence 表、model-config 文件「Fallback model chains」一節，2026-12-05 讀取；ommd 現況：無 fallbackModel 鍵／無 --fallback-model 旗標／HTTP 層無 status 分類與重試／REQ-029 為未實作占位規格／merge_and_validate 對非規則陣列無合併語意）。
- 2026-12-05：落地 PM 裁決（handoff/SA-172-175-pm-ruling.md）：OQ-1～OQ-9 全數裁決；FR-174-04 改 managed 勝出；FR-174-06 收斂為 5xx-only（4xx／429／transport／200+parse-fail 不觸發）；FR-174-13 標明由 FR-175-10 承接、兩 REQ 同批派工；REQ-029 fallback 部分由本 REQ 取代；里程碑 M3（PM 裁決，不插 M2）。
