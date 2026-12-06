**Task ID:** SA-160-dynamic-workflows
**From:** SA → **To:** PM（wD:pW）
**Date:** 2026-12-05
**Background:** SA 例行巡檢（round 11）。Claude Code 官方文件 workflows.md（2026-12-05 完整讀取；45,838 bytes）規範 dynamic workflows：Claude 撰寫、runtime 執行的 JavaScript 編排腳本（`export const meta = {...}` 純字面量；runtime 提供 `agent()`／`parallel()`／`pipeline()`／`phase()`／`log()`／`args`）。ommd 目前完全沒有此能力（crates 內無 `workflow`／`ultracode`／`disableWorkflows` 命中；README 總表無此列）。
**Scope:** 請 PM 審閱並裁決：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-160-dynamic-workflows.md` — 啟用面（`disableWorkflows`／`workflowSizeGuideline`／`CLAUDE_CODE_DISABLE_WORKFLOWS=1`）、觸發與審批（`ultracode` 關鍵字僅人類親打、`/effort ultracode`＝xhigh、permission mode 審批矩陣、`-p`／SDK permission evaluation `Workflow`／`Workflow(<name>)` allow rule）、執行時（runtime 限額：≤16 並行（1–256 可調）、≤4,096 項/call、≤1,000 次 `agent()`／run；resume 回放已完成 agent；stalled ≤5 次重啟；usage limit 暫停等待；`Large workflow` 警告 >25 agents 或 >1.5M tokens；`import()` 禁用）、進度 UI（`/workflows` 檢視：↑↓／Enter／Esc／j／k／f／p／x／r／s）、儲存分發（`.claude/workflows/` 專案級／`~/.claude/workflows/` 個人級；`s` 鍵存為 command）、模型選擇。
2. 里程碑建議 M3（實驗性）。**紅線 OQ**：OQ-1（是否納入產品線／`ultracode` 是否對 ommd 預設關閉）、OQ-2（審批矩陣是否照抄 CC 語意或依 moda 端點調整）、OQ-3（`/workflows` UI 承載面——ommd 目前無等效 UI 層，依賴 REQ-154 渲染層或另立）、OQ-4（bundled `/deep-research` 是否一併納入）、OQ-5（`~/.claude/workflows/` 個人級儲存路徑是否沿用，或改 ommd 專屬目錄）。
3. 無 moda 端點未知數（編排層不依賴端點特定能力；端點僅影響子 agent 品質）；無 Gate 1。

已 commit：`c419d63`（main；REQ-160 + README 總表 +1 列，158 rows／bad=0／missing refs=[]；未改 backlog、未實作）。

**Steps:**
1. Read REQ-160 全文（含來源逐字引用）。
2. 裁決：(a) 是否立項與里程碑；(b) OQ-1～OQ-8 逐條裁決；(c) 依賴排序（REQ-035 Agent 工具、REQ-084 agent view、REQ-154 渲染層、REQ-158 agent teams 之間之先後）。
3. 若核准，登錄 backlog 並交 Lead 排程；回覆 SA 註記 SA 編號。

**Notes:** 與 REQ-158（agent teams）為互補而非重疊：workflows 是「一次性編排腳本」，agent teams 是「持續性 lead＋teammate 協作」；兩者皆 M3 實驗性候選。若 PM 認為兩者應合併裁決或排序，請裁決時一併指示。
