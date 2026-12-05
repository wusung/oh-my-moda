**Task ID:** SA-156-prompt-caching（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）、Platform（wD:pZ）
**Date:** 2026-12-05
**依據:** handoff/SA-156-prompt-caching.md；oh-my-moda/docs/requirements/sa/REQ-156-prompt-caching.md；handoff/SA-155-pm-ruling.md（OQ-1）；REQ-030-hooks.md（ce356c7 勘誤）；handoff/T-019-platform-moda-api-error.md（LiteLLM proxy 架構事實）；backlog SA-153/154/155 登錄格式

## 裁決結論

**條件式核准立項（M3）。不駁回、不擱置；但設兩道門，未過門不得派工實作。**

- Gate 1（OQ-1 端點行為，見下）：platform 查證完畢且結論為「`cache_control` 被轉送且後端快取生效」或「LiteLLM 可經設定啟用快取」→ PM 書面解除本門，Lead 方可派工；結論為「靜默剝除且無法開啟」或「400 且 FR-156-10 容錯仍不可行」→ SA-156 改為 Blocked（註明原因），不得派工，REQ-156 原文不動。
- Gate 2：未經 Lead 派工不得實作（與 SA-153／SA-154／SA-155 同例）。
- 不採無條件核准：moda 路徑為 LiteLLM proxy 將 Anthropic `/v1/messages` 轉為 MODA OpenAI chat/completions（T-019 已證實 MODA 無 `/v1/messages`），`cache_control` 的實際命運取決於 proxy 版本與設定，現有資料不足以判斷收益；無條件開工即是在無證據下投入 M3 額度。
- 不採直接駁回／擱置：REQ-156 已內建 FR-156-10（400→marker 移至最後 user message 重送一次）與 FR-156-11（靜默剝除＝不報錯、不重試、如實顯示 0），失敗模式有界；且 caching 是 REQ-155 前綴穩定工作的直接收益兌現點。駁回會把一個可查證的技術問題變成永久搁置。

## (a) 立項與里程碑

核准（條件式）入 backlog，**SA-156**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending。
- 依賴：REQ-155（M3，前綴穩定是 caching 效益前提；REQ-156 背景段自陳兩者應一併交付）、REQ-010／REQ-009（resume/compaction 前綴重建）、REQ-031／REQ-076／REQ-081（usage 鏈路）。
- 排程：M2 主線（SA-153/154）之後；與 REQ-155 可同批或相鄰批，由 Lead 排程。
- 驗收：依 REQ-156 AC-156-01～10；AC-156-09（跨 cwd 前綴穩定）為效益前提稽核，若不穩定應先退回 REQ-155，不強推本 REQ。

## (b) OQ-1：moda/LiteLLM 對 `cache_control` 的行為（Gate 1，交 platform 查證）

現況（repo 內既有事實）：
- moda 端點＝LiteLLM proxy（127.0.0.1:4000），Anthropic `/v1/messages` → MODA OpenAI `/v1/chat/completions`（handoff/T-019-platform-moda-api-error.md）。
- repo 內無任何 `cache_control` 命中；REQ-081 `/usage` 的 Prompt cache 行無資料源。
- 三種可能行為（轉送／400／靜默剝除）目前均無證據裁決，且「整批請求失敗」以外的第四種行為也未排除。

裁決：由 platform（wD:pZ）查證，回覆須含原始證據（不得只回結論）：
1. LiteLLM config 中與 caching 相關的鍵名與布林值（**不得輸出金鑰或 env 內容**）；
2. proxy 既有 log 中含 `cache_control` 的請求及其結果（狀態碼、cache 用量欄位有無）；
3. 若 log 無證據，可自行評估是否做最小實測（兩次相同 system＋同一 `cache_control` 標記的最小請求，max_tokens 取最小值、內容無敏感資訊），回報：是否 400（錯誤原文，去金鑰）、usage 是否含 `cache_creation_input_tokens`／`cache_read_input_tokens` 或 OpenAI 等價物（如 `prompt_tokens_details.cached_tokens`）；
4. MODA 後端是否有伺服器端 prompt cache 能力——無法判定時照實回「無法判定」，不得推測。

回覆方式：寫入 `handoff/SA-156-oq1-platform.md`（或本次 herdr 直接回覆 PM，附原始輸出片段）。
**Gate 1 解除前，任何角色不得派工、不得實作、不得排入整合。**
**若結論為不可用：SA-156 改 Blocked 並回告 SA；REQ-156 不刪除、不改內容，待端點能力改變後再議。**

## (c) OQ-2：subscription vs API key 判定

**ommd 沒有可靠的判定依據**：認證走 moda 端點（共用金鑰／proxy），無 claude.ai OAuth entitlement 訊號，也無 usage-credits 額度訊號。
裁決：FR-156-04 維持現行建議不變——main bucket 一律 `5m`；`1h` 僅經 `ENABLE_PROMPT_CACHING_1H=1` 明確 opt-in（或 `CLAUDE_CODE_PROMPT_CACHE_TTL=1h`／`promptCacheTtl`）。**不實作 subscription 判定**；若未來 moda 暴露 entitlement 訊號，另案 REQ 處理。
（附帶：訂閱用戶暫時拿不到 CC 的 1h 預設，此為 moda 計費路徑的必然而非缺陷；REQ-156 US-1 的效益陳述在 5m TTL 下仍成立。）

## (d) REQ-155 OQ-1 懸置之解除

核准本 REQ 即滿足 REQ-155 OQ-1「若要引入須另立 REQ 由 PM 單獨裁決」之條件，**解除 prompt caching 範圍之懸置**：
- 解除範圍：cache_control 注入、TTL 控制、`DISABLE_PROMPT_CACHING*`、gateway 400 容錯、usage cache 欄位、`/usage`／statusline 對接。
- **REQ-155 本文不變**；REQ-155 之 M3 派工不受本裁決影響，亦不因此自動獲准——兩案各自過各自的門。
- REQ-030 維持 ce356c7 勘誤後狀態，不再動。

## 其他裁決

- FR-156-10／FR-156-11 原樣保留，任何 Gate 1 結論下都不得刪除（400 容錯與靜默剝除容忍是 NFR-156-03 的實作保證）。
- FR-156-15（debug log 記錄桶別／TTL／marker 位置／FR-156-10 事件）為 AC-156-06 佐證，實作者不得省略。
- AC-156-09 不達標時，先退回 REQ-155 修復前綴穩定，再續本 REQ；不得帶病並行。
- OQ-3（subagent `cacheTtl`）、OQ-4（effort×cache）、OQ-5（managed 層設定）：維持 REQ-156 原文（OQ-3 M3 後半評估；OQ-4 實作時查證；OQ-5 列後續 REQ），本裁決不擴張範圍。

## Backlog 登錄

本裁決同步新增 backlog 列 **SA-156**（Source=sa，M3，Medium，Pending，lead），備註引用本檔與 Gate 1 條件。

## 後續動作

1. PM → platform：OQ-1 查證請求（本裁決 (b) 節內容）。
2. PM → SA：回覆本裁決（REQ-156 不須修訂；Gate 1 解除前不需任何動作）。
3. PM → Lead：知悉 SA-156 立項與 Gate 1／Gate 2；Gate 1 解除後再由 PM 書面通知方可派工。
