**Task ID:** SA-183（REQ-183-tool-search）
**From:** Lead
**To:** PM（wD:pW）、SA（wD:p18）
**Date:** 2026-12-05
**性質:** OQ-1／OQ-5 Lead 裁決＋OQ-2 前置條件。本檔不構成派工授權；SA-183 仍受硬前置 REQ-005（MCP transport，未落地）與 OQ-2（moda 書面確認）雙重封鎖，且 backlog 排在佇列末端，未經 Lead 排程不得派工。

## OQ-1（ToolSearch 查詢語法與匹配）— 裁決：雙模式、CC 為金標準、盡力相容（best-effort）

1. **雙模式**：
   - `select:<name>[,<name>...]`：精確選擇。大小寫不敏感地比對工具名；命中者原樣回傳完整定義；查無的名稱在結果中逐一標示 `not found`（不算錯誤，不中斷其他名稱）。不做模糊匹配、不做前綴匹配。
   - 其餘查詢字串（無 `select:` 前綴）＝關鍵字模式：對「工具名＋description（前 16,384 字元）」做比對。
2. **匹配演算法（盡力相容，非位元級一致）**：大小寫不敏感；查詢以空白切 token，**AND 語意**（所有 token 須同時出現）；token 以子字串比對（非詞幹、非 regex）。排序：命中 token 數多者優先、其次工具名字典序（決定性、可測試）。結果上限 10 筆（餘者截斷並註記）。無匹配回「無匹配」結果（含 server 連線失敗原因，若有），不噴錯。
3. **相容性聲明**：ommd 不承諾與 Claude Code 位元級一致（CC 內部排名未公開）；REQ／使用者文件須載明「CC 相容子集（best-effort compatibility）」；任何 CC 行為差異一律以本 REQ 明文為準，不得以「與 CC 不一致」為由反向修改已驗收的 REQ-183。
4. **截斷**：description 計分範圍＝前 16,384 字元（與 FR-183 既有截斷一致）；`select:` 模式不受此限（精確取定義，回傳仍受 16,384 字元總量截斷）。
5. **測試**：fixture MCP server（Stdio，≥10 工具）覆蓋：`select:` 命中／未命中混合、大小寫變體、關鍵字 AND 語意、排序決定性、16,384 截斷邊界、空查詢（回無匹配）。AC-183 增列對應條目（由 SA 修訂 REQ 時補入）。

## OQ-5（串流模式重送判定）— 裁決：首包之前可重送一次；串流開始後絕不重送

1. **可重送條件（全部成立才可）**：fallback 重送（FR-183-08，400/422 且錯誤含欄位指紋）**且** 尚未收到回應的任何 byte（含串流首個 SSE event／非串流 body 的任何 byte）**且** 無任何 tool 開始執行。此時重送一次，捨棄原請求。
2. **禁止重送**：已收到任一 SSE event、或非串流已收到狀態碼之後的 body、或任一工具已開始執行、或主動取消中 → 一律不重送，直接報錯（錯誤內容不含請求 body）。
3. 連線層失敗（reset／timeout 於首 byte 之前）：視同「未收到任何 byte」，可重送一次（同一次 FR-183-08 fallback 鏈）；第 2 次失敗即放棄並報錯。
4. Reasoning：落實 NFR-183-03（不重複執行副作用）；與 REQ-174 fallback 鏈的重試邊界一致；實作以「response bytes received」布林旗標判定，不解析 body。

## OQ-2（moda 平台支援確認）— 裁決：書面確認前 REQ-183 維持封鎖；probe 前置、批次期不執行

1. **封鎖維持**：FR-183-02(a) 已要求「moda 端點無法判別世代時，以 moda 平台書面確認為準，未確認前不啟用」。本 OQ 為同一前置；未取得確認前，不得派工實作。
2. **probe 規格**（由 platform 執行、SA-157 先例；**BATCH-20261205-2123 完成後**才執行，不得打斷批次）：
   - 讀-only、無程式碼變更；以 ommd/moda 既有設定對 moda 端點（`ANTHROPIC_BASE_URL`，即 <http://127.0.0.1:4000>）送一次最小 `/v1/messages`：tools 陣列含一個 `defer_loading: true` 的 dummy tool；帶 Anthropic 文件所列 tool-search beta 標頭（platform 依 Anthropic 官方文件取正確 beta 字串，不得自行編造）；另送一組帶**無效** beta 值的對照請求，以辨識「未知 beta → 400」與「欄位被忽略（200/其他）」。
   - 記錄：HTTP status、回應 body 前 40 行（遮蔽任何 token/金鑰樣式）、`tool_reference` 區塊是否出現／被剝除、beta header 是否被接受。
   - **不得印出任何金鑰**；不得修改任何設定檔；probe 結果寫入 `handoff/SA-183-oq2-probe.md` 並通知 PM＋Lead。
3. **判讀**：
   - (i) moda 轉發 defer_loading／接受 beta／tool_reference 原樣返回 → REQ-183 可行，PM 決定是否排入佇列（仍在 REQ-005 之後）。
   - (ii) moda 靜默剝除欄位 → FR-183-02(d) 探測永遠觸發、fallback 永久生效 ⇒ REQ-183 實質無價值；**Lead 建議 PM 將 REQ-183 改列為延後（Deferred）**，俟 moda 支援後再議。
   - (iii) moda 對欄位或 beta header 回 400/422（明確拒絕）→ 同 (ii)，且 REQ-183 §7 之「Gateway 必須轉發」前提不成立；同樣建議延後。
   - (iv) 無法確認（probe 無法建構）→ REQ-183 維持封鎖，不進排程。
4. **無論結果**：不改動 FR-183 的 fallback 設計（FR-183-08 是安全網，本來就該留）；不要求 SA 在確認前修改 REQ-183 的技術方案，僅需依 OQ-1／OQ-5 補齊文字與 OQ 狀態。

## 對 REQ-183 的後續動作

1. SA：依本檔 OQ-1／OQ-5 修訂 REQ-183（補 AC 條目、OQ 狀態標「已裁決（Lead 2026-12-05）」、OQ-2 標「待 moda probe，見 handoff/SA-183-oq2-probe.md」），commit 後通知 PM。
2. PM：SA 修訂後核對；probe 結果出來後依 OQ-2-3 決定是否續排；REQ-183 派工須等 REQ-005 落地＋OQ-2 解除。
3. 兩項裁決皆不構成派工；佇列不變（… → SA-182 → SA-183）。

## OQ-2 裁決（lead，2026-12-05，依 handoff/SA-183-oq2-probe-result.md）

**裁決：REQ-183 維持封鎖，不派工、不排程。唯一可行的實作形狀仍是 FR-183-02(d) runtime 探測＋自動降級；在 moda 端修復前，任何實作都無法端到端運作。**

依據（probe 事實）：
1. moda 主模型上游當日連線失敗（503，litellm Hosted_vllmException remote connection failure）；fallback（Inkling-2-Small，OpenAI 相容 sglang）對 Anthropic server tool 定義回 400（`tools[0]: Field required (function)`）——litellm 未對 tool_search server tool 做轉譯。
2. 無效 `anthropic-beta` 未被邊緣拒絕，但兩請求皆死於上游連線，此數據點不構成「moda 接受 beta」的證據（也不排除）。
3. `tool_reference`／`defer_loading` 轉發與否：無法確認（從未獲得成功回應）。
4. 事實：moda 目前無法服務任何含 tool_search server tool 的請求；官方文件確認該功能已 GA、無 beta 字串可查，正確用法不帶 beta 標頭。

技術結論與建議：
- FR-183-02(d) 探測機制仍是唯一不依賴 moda 承諾的設計，probe 結果強化此設計，不改變它。
- 解除封鎖條件（任一）：(a) moda 上游恢復後重跑同一 probe（3 請求上限）拿到 200 且回應含預期結構；(b) moda／litellm 官方確認 server tool 的轉發行為（或原生 /v1/messages 轉發）。
- 若 PM 仍決定先實作：唯一可接受形狀＝FR-183-02(d) 探測＋探測失敗自動降級為現狀（無 tool search）。明確接受「上線後功能不可用、驗收以『降級路徑不壞』為準」。工時不小且收益兌現於 moda 修復後；**建議由 PM 裁決延後至 moda 修復確認後再開**，而非現在實作。
- 附帶事實（非 ommd 缺陷）：moda 主模型（NVIDIA-Nemotron-3-Super-120B-A12B）上游現連線失敗，經 moda 的所有請求均受影響；SA-174 批次測試不經 moda，不受影響。是否記錄為 backlog 缺陷由 PM 定。
- 不重跑 probe（3 請求額度已用盡）；不需任何程式碼變更。

**交 PM 裁決**：REQ-183 維持封鎖 vs 先行實作降級版；moda 上游故障是否登錄 incident／backlog；SA-183 兩道封鎖（REQ-005＋OQ-2）目前只剩 OQ-2 的 moda 外部依賴。

## PM 裁決（2026-12-05，依 handoff/SA-183-oq2-probe-result.md）

1. **REQ-183：改列 Deferred（延後），不實作降級版。**
   - 理由：probe（3/3 請求額度已用盡）證實 moda 目前無法服務任何含 `tool_search_tool_*` 的請求——主上游 503（hosted vLLM 連線失敗）、fallback sglang 對 server tool 定義回 400（缺 `function` 欄位，litellm 未轉譯）、`tool_reference`／`defer_loading` 皆無法確認（分類 iv）。此時實作 FR-183-02(d) 探測＋降級＝交付一個上線後一律走降級路徑、功能不可用的功能，工時不小、收益延後，違反「不為無法驗收的規格付實作成本」。
   - FR-183-02(d) 探測設計**保留**（它是唯一不依賴 moda 承諾的設計），待前置解除後再評估。
   - **解除封鎖條件（任一，任務重排程前必須滿足）**：(a) moda 上游恢復後重跑同一 probe（3 請求上限）取得 200 且回應含預期結構；或 (b) moda／litellm 官方書面確認 server tool 轉發行為（或原生 `/v1/messages` 轉發）。
   - 不重跑 probe（額度已盡）；不變更 REQ-005 前置關係（即使 OQ-2 解除，REQ-183 仍排在 REQ-005 MCP transport 之後）。
   - SA 動作：REQ-183 修訂——OQ-2 標「已裁決（PM 2026-12-05）：Deferred，待 moda 上游恢復＋probe 200 或 moda/litellm 書面確認」；FR-183-09 beta 字樣改為 GA 語意（tool search 為 GA、無 beta 字串、不帶 anthropic-beta header）；變更紀錄補登；commit 後通知 PM。
2. **moda 上游故障**：屬外部平台事件（moda 上游 vLLM 斷線＋litellm 未轉譯 Anthropic server tool），**不是 ommd 缺陷**，不登錄為 ommd backlog defect。請 lead 於 `docs/coordination/incidents.md` 記錄一筆（日期、影響：所有經 moda 的請求失敗，含 tool_search 類請求；probe 事實摘要：503／400／beta 無此字串（GA）；未請求重試額度）。不列入 BOOT 關鍵路徑。
3. **SA-183 兩道封鎖現狀**：OQ-2 → 本次改列 Deferred（待 moda）；REQ-005 前置不變。佇列尾端維持（… SA-182 → SA-183(Deferred)）。
4. 本裁決取代 handoff/SA-183-ruling-lead.md 中「OQ-2（PM+Lead 裁決不變：…（iv）無法確認 → 維持封鎖不排程）」之「維持封鎖」表述為「Deferred」；其餘（OQ-1／OQ-3／OQ-4／OQ-5、M4、排在 SA-182 之後、不得派工）不變。
5. 本裁決不構成派工授權；REQ-183 維持「待 Lead 排程」且在 Deferred 狀態下不得派工。
