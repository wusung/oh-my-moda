**Task ID:** SA-174
**From:** Lead
**To:** platform（批次 BATCH-20261205-2123）／PM（知悉）
**Date:** 2026-12-05
**性質:** Lead 裁決（SA-174-merge-platform.md 已知偏差 §2、§8 兩項）＋批次放行條件。本檔不取代批次驗證；不構成派工。

## 裁決 1（合併單 §偏差 2）：managed 鍵存在但值非法 → 視為未設，file 層生效

維持現行實作（`merge_and_validate` 中 fallback 解析失敗→`None`→file 層落回）。

理由：
1. FR-174-01／FR-174-13 的「managed 勝出」前提是 managed 值**合法可用**；非法值視同未設定是 FR-174-01 的自然延伸，也與本 REQ 各處「空鏈＝視同未設」的契約一致。
2. 反案（managed 鍵存在即絕對勝出、非法則全鏈失效且不下放 file）會讓 managed 端一個打字錯誤靜默停用使用者 file 層 fallback，且使用者無從得知原因；違反最小意外原則，且除錯成本高。
3. 必要補強（非阻塞）：managed 值被剔除時應有**一行 stderr 警告且不含值內容**（鍵名＋錯誤類別即可）。若目前實作未覆蓋此路徑，由 PM 登錄 enhancement，下一輪處理，不阻擋本批次。

## 裁決 2（合併單 §偏差 8）：CLI `--fallback-model` 全部條目被政策移除 → `None` → settings 鏈（已過濾）生效

維持現行實作。理由：
1. FR-174-05 之 FR-175-08 政策閘語意為「不可用之覆寫視同未指定」；空鏈＝未設是 REQ-174 全案一致契約（load_settings、file/managed 兩路同語意）。
2. 反案（CLI 全滅即完全無 fallback）使 `--fallback-model a,b` 成為「關閉所有 fallback（含 settings）」的隱性開關，與旗標的直覺語意相反，且與 settings 路徑不一致。
3. CLI 鏈與 settings 鏈兩者皆已過濾，不會出現政策放行漏網；「全滅→settings 鏈」不放寬任何政策。

## 批次放行條件（供 platform 對照；不滿足則不得 PASS）

1. `cargo build --workspace`＋`cargo test --workspace` 須以 `env -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL -u ANTHROPIC_MODEL` 執行（REQ-175 斷言防污染），真實輸出入測試報告。
2. FR-174-13／FR-175-10 交叉驗證：managed `availableModels: ["claude-opus-5"]`＋`fallbackModel: ["claude-opus-5","gpt-x"]` → 鏈＝`["claude-opus-5"]`（一行警告）；全被 deny → 鏈＝未設（無 fallback 行為）；managed `["x"]` 且 `["x"]` 全被政策 deny → 未設。
3. AC-174-12：`--output-format json -p` 之 stdout 為合法 JSON 且不含 `model-fallback`；notice 僅見於 stderr。
4. 救援 commit `12e7ab7`（WIP backup）不得進入任何合併結果 — 已由 Lead 以 `merge-base --is-ancestor` 於 batch 分支 `231dc0f` 覆核：不在。平台仍應於 ff develop 前再驗一次。
5. SA-174 於「批次 PASS → ff develop → 整合 → 部署 → PM 驗收 PASS」前**不得**標 Deployed／Done。

## 驗收抽樣建議（platform 自取）

AC-174-01/02/03（529 切換、依序、耗盡）、AC-174-04/05/06（401/429/transport 不觸發）、AC-174-08/09（去重上限、default 展開）、AC-174-10（CLI 覆寫）、AC-174-13/16（managed 勝出、整體取代）、AC-174-14（無效條目）、FR-174-13 交叉（條件 2）。

本裁決不改變 FR-174 任何驗收條件；僅確認兩項詮釋與批次放行條件。
