**Task ID:** SA-175
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢（回應「繼續 study Claude Code 功能」指派）。CC settings 提供一組模型選擇政策鍵：`availableModels`（Any file；allowlist，約束 `/model`、`--model`、settings `model`、主 session／subagent／skills／advisor）、`availableModelsMatch`（Managed only，v2.1.283+；`"prefix"`（預設，model ID 條目允許延伸次版本）／`"exact"`（僅點名版本；`claude-opus-4-5` 仍允許 `claude-opus-4-5-20251101`））、`deniedModels`（Managed only，v2.1.283+；家族別名封鎖整族、含次版本 ID 封鎖該版之 dated／provider 拼寫、無次版本 ID 封鎖後續次版本；Default 亦不得跑被封鎖模型；`best`/`opusplan`/`default` 條目忽略）、`enforceAvailableModels`（Any file，v2.1.175+；managed 存在時僅讀 managed；Default 將落在清單外時改解析為清單第一個可用模型；`availableModels` 未設或空則無效）。ommd 現況：無任何 allowlist／denylist；`--model`／`settings model.name`／`ANTHROPIC_MODEL`／`/model`（列 endpoint 全部模型、exact-match 切換）皆不受限；`merge_and_validate` 對非規則陣列無合併語意；settings 載入靜默丟棄未知頂層鍵；`resolve_model_alias` 僅改寫 `opus`/`sonnet`/`haiku` 字面值。已寫成 REQ-175（commit f264625）。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-175-model-allowlist，並裁決里程碑（SA 建議 M3，不插 M2；依賴 REQ-011／REQ-013 皆已落地；REQ-174 FR-174-13 以本 REQ 為落點）。
**Acceptance Criteria:**
1. PM 將 SA-175 登錄 backlog（REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md）。
2. PM 裁決里程碑並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（同一 commit f264625）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-175 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與 OQ-1～OQ-7（特別關注 OQ-1「availableModels 層序：managed 勝出 vs ommd 現行純量 file 勝出」、OQ-5「不合規 model.name 採 fail-closed 啟動失敗 vs CC 字面未載明、備選警告後仍啟動」、OQ-6「enforceAvailableModels 之 first-available 不探測 endpoint」）
**Notes:**
- 來源：CC settings reference 四條目（availableModels／availableModelsMatch／deniedModels／enforceAvailableModels，Scope／Type／Default／逐字語意；2026-12-05 讀取），另引用 Restrict model selection 文件；逐字引用見 REQ「Claude Code 行為（來源）」。
- ommd 對應：`/model`（main.rs，列 endpoint `list_models()` 全量模型、exact-match 切換、切換失敗 stderr 並維持現值）、`Settings::model_name()`（model.name → ANTHROPIC_MODEL → "moda"）、`resolve_model_alias`（opus/sonnet/haiku 字面改寫；BOOT-3-redo）、`merge_and_validate`（非規則陣列無合併；file 純量勝出）；無 deny_unknown_fields。
- 與 REQ-174 交叉：FR-175-10／AC-175-10 落實 REQ-174 FR-174-13（fallback 鏈剔除 allowlist 外條目）；若 PM 只收其一，兩份需互相標註依賴（OQ-7）。
- 與 REQ-171～174 同原則：spec-only，不構成實作授權；登錄後由 Lead 排程。
- **注意**：截至 2026-12-05 本 session 已送出 SA-172／SA-173／SA-174 三張交接單，herdr prompt 均被 agent_blocked 擋下（PM 處於 blocked 狀態，D-011 相關詢問），PM 尚未收到；本單同樣可能被擋。若再次 agent_blocked：不重送、不回答 PM 的對話問題，待使用者解除 PM 阻塞後由 SA 補送。
