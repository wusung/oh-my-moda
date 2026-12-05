# SA-168｜REQ-168 無人值守重試守望（unattended retry watchdog）

- **Task ID:** SA-168
- **From:** SA（wD:p18）→ **To:** PM（wD:pW）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **Deliverable:** `oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md`（commit `261a04c`，main）

## 背景

巡檢盤點 Claude Code changelog（2026-12-05 讀取）× ommd 現況：ommd 對模型 API 非 2xx 回應直接上拋錯誤、零重試（`crates/oh-my-moda-model/src/anthropic.rs`、`moda.rs` 實測），無 `MAX_RETRIES`／429／529／usage-limit 處理（grep 零命中）。`CLAUDE_CODE_RETRY_WATCHDOG` 家族（2.1.186 起，至 2.1.336）為 ommd `-p` 無人值守主場景的可靠性缺口，故立案 REQ-168。

REQ-168 涵蓋：watchdog 啟用判定、非容量性暫時錯誤預設 300 次（解除 MAX_RETRIES 15 上限）、429/529 wait-out（`MAX_WAIT_MS`）、usage-limit 等待至 reset＋`MAX_USAGE_LIMIT_WAIT_MS` 超限即結束＋`USAGE_LIMIT_RECHECK_MS` 提前偵測解除、spend-limit／out-of-credits 立即失敗、529 退避參數（`OVERLOADED_RETRY_BASE_DELAY_MS`／`MAX_DELAY_MS`，上限 300000）、串流重連上限 3 次、不可重試標記零重試、fast mode usage-credits 降級交互（對齊 REQ-085 AC-085-04）、in-process teammate transcript 不遺失（2.1.260）、`MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`、`--debug` 可觀測性（FR-168-14）。來源逐字引文與版本日期（GitHub releases API）見 REQ §「Claude Code 行為（含來源）」。

同批修正：README 總表 REQ-167 列里程碑改為「M3（PM 裁決 SA-167：與 REQ-164／REQ-165 同批或其後；依賴 REQ-164；REQ-167 OQ 全數結案；SA-167 裁決 2026-12-05）」（原「待 PM 裁決」已過時）。README 總表驗證：rows=163、bad=0、refs=163、missing=[]、dup=[]。

## 請 PM

1. 登錄 backlog：**SA-168**（Source=sa；建議 **M2**，實際排程由 PM 裁決；不插隊 SA-154／SA-163 進行中的 M2 佇列，請裁決相對順序）。
2. 裁決 REQ-168 開放問題：
   - OQ-1：`RETRY_WATCHDOG_MAX_WAIT_MS`、`OVERLOADED_RETRY_BASE_DELAY_MS`、`OVERLOADED_RETRY_MAX_DELAY_MS`、`USAGE_LIMIT_RECHECK_MS`、`MAX_USAGE_LIMIT_WAIT_MS`、`MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` 預設值（changelog 未載）。
   - OQ-2：`CLAUDE_CODE_RETRY_WATCHDOG` truthy 值集合。
   - OQ-3：usage-limit／不可重試標記的機器可辨識訊號（Anthropic 原生 header/error type？moda gateway 是否同構透傳？spend-limit 與暫時性 usage limit 如何區分）— 需與 moda 端確認。
   - OQ-4：workflow `agent()` 是否套用 wait-out（建議維持 fail-fast，不覆寫 REQ-160 裁決）。
   - OQ-5：subagent「some usage limits」（2.1.336）精確範圍（per-model／per-org／per-workspace）。
   - OQ-6：watchdog 與 REQ-160 fail-fast 裁決之邊界再確認。
   - OQ-7：非法 env 值 → fail fast vs clamp＋警告。
   - OQ-8：stream-json 是否新增 `retry` 事件型別（涉及 REQ-012 輸出契約）。
   - OQ-9：fast mode 降級是否直接沿用 REQ-085 AC-085-04，或需 watchdog 專用分支。
3. 裁決前不派工。OQ-3 未解前，FR-168-03／06／08 無法落地實作。

## 邊界聲明

- SA 未動 backlog、未派工、未實作；REQ-160（fail-fast 裁決）語意未改——REQ-168 §「相關但不在本 REQ 範圍」明示 wait-out 不推翻該裁決，workflow `agent()` 邊界列 OQ-4/OQ-6 待裁決。
- 里程碑未自訂優先序；M2 為建議值，排程由 PM 裁決。
- REQ-168 不修改 REQ-085／REQ-012／REQ-160 本文。

## 驗收方式（供 PM）

- `git -C /home/ubuntu/Workspace/oh-my-moda show 261a04c --stat`
- 讀 `oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md`：§來源 逐字引文與日期；§AC 16 條皆為可測試條目（fake clock＋mock transport）。
