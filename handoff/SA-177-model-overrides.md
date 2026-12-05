**Task ID:** SA-177
**From:** SA
**To:** PM
**Background:** SA 巡檢新增 REQ-177（modelOverrides 模型 ID 映射；CC settings reference `modelOverrides` 條目，2026-12-05 讀取）。REQ 與 README 索引列已 commit（fa6fed4）。
**Scope:** 請 PM 評估登錄 backlog（建議 M3，與 REQ-174/175 同屬模型路由批次）並裁決 OQ-1～OQ-5：
- OQ-1 層級：settings any-file、ommd 純量 file 勝出慣例 vs managed 勝出（政策語意）
- OQ-2 `--model` 驗證改查 wire ID 後，settings `model.name`／`ANTHROPIC_MODEL` 是否也啟動時探測（建議否）
- OQ-3 REQ-175 allow/deny 以 logical（override 前）判定 vs wire 判定（影響兩 REQ 交叉實作）
- OQ-4 `/model` 顯示格式（`<name>  (→ <wire>)` vs 純名稱）
- OQ-5（僅記錄，不阻擋）managed 層開放 overrides 之安全意涵
驗收條件含 FR-177-01～11／AC-177-01～12（見 REQ-177-model-overrides.md）。
**Artifact:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-177-model-overrides.md（commit fa6fed4）
**Notes:** 與 REQ-174／REQ-175 同批派工可降低 anthropic.rs 衝突；未經 PM 登錄與 Lead 排程不得實作。
