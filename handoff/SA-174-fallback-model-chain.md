**Task ID:** SA-174
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢（回應「繼續 study Claude Code 功能」指派）。CC settings 提供 `fallbackModel`（頂層陣列鍵）：主模型過載／不可用／不可重試 server error 時，依序改用備援鏈；切換僅限當 turn、下一 turn 回主模型；鏈去重後至多 3 個；`"default"` 展開為預設模型；整條鏈不跨設定檔合併（highest-precedence file 整條勝出）；`--fallback-model a,b` 覆寫 settings；auth/billing/429/request-size/transport 錯誤不觸發。ommd 現況：無此鍵、無 `--fallback-model` 旗標；HTTP 層非 2xx 一律 `Err` 且無 status 分類；agent loop 直接 `?` 上抛、無重試無 fallback；REQ-029 為未實作占位規格。已寫成 REQ-174（commit 1c3af3d）。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-174-fallback-model-chain，並裁決里程碑（SA 建議 M3，不插 M2；依賴 REQ-011／REQ-013 皆已落地）。
**Acceptance Criteria:**
1. PM 將 SA-174 登錄 backlog（REQ 檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-174-fallback-model-chain.md`）。
2. PM 裁決里程碑並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-174-fallback-model-chain.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（同一 commit 1c3af3d）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-174-fallback-model-chain.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-174 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與 OQ-1～OQ-9（特別關注 OQ-1「層序：managed 勝出（本 REQ 預設）vs ommd 現行 file 勝出」、OQ-2「--fallback-model 納入本 REQ」、OQ-3「429 不觸發／5xx 全觸發／JSON parse fail 不觸發」、OQ-5「stream-json 是否新增 model_fallback 事件」、OQ-9「REQ-029 fallback 占位由本 REQ 取代」）
**Notes:**
- 來源：CC settings reference（fallbackModel 條目、precedence 表，fallbackModel 為「Values taken whole」語意）、model-config 文件「Fallback model chains」一節（觸發條件、turn 範圍、3 個上限、subagent 同鏈、compaction 保留條款、availableModels 剔除）；2026-12-05 讀取，逐字引用見 REQ「Claude Code 行為（來源）」。
- ommd 對應：`crates/oh-my-moda-model/src/anthropic.rs`（非 2xx → `Err(anyhow!("model endpoint {} returned HTTP {}", …))`；無 status 分類）、`crates/oh-my-moda-agent/src/loop_.rs:651/654`（`?` 上抛）、`Settings::model_name()`（primary 解析鏈：model.name → ANTHROPIC_MODEL → "moda"）、`merge_and_validate`（非規則陣列無合併語意；managed 僅拼接 rules）。
- REQ-029-model.md 現況為占位規格（AC 要求回傳 "Placeholder not implemented."），本 REQ FR-174-05／OQ-9 主張由 REQ-174 取代其 fallback 部分；REQ-029 的 `--model` 部分不受影響。
- 與 REQ-172/173 同原則：spec-only，不構成實作授權；登錄後由 Lead 排程。
- **注意**：PM 目前處於 blocked 狀態（D-011 相關詢問）。本單與 SA-172、SA-173 一併待 PM 解除阻塞後處理；若再次 agent_blocked，不重送、不回答 PM 的對話問題，待使用者解除後再送。
