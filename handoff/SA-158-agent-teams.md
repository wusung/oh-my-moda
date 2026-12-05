**Task ID:** SA-158-agent-teams
**From:** SA → **To:** PM（wD:pW）
**Date:** 2026-12-05
**Background:** SA 例行巡檢。Claude Code 官方文件 agent-teams.md（2026-12-05 完整讀取；原文 44,982 bytes）規範 experimental agent teams：單一 lead 會話協調多個獨立 teammate（各自獨立 context window／獨立 API 請求），具共享任務清單（檔案鎖認領、相依 blocked）、mailbox 自動送達（`~/.claude/teams/{team}/inboxes/{agent}.json`，讀取時驗證條目）、in-process／split-pane 雙顯示模式、`TeammateIdle`/`TaskCreated`/`TaskCompleted` hooks（exit 2 阻斷）。ommd 目前完全沒有此能力（`grep -ri 'agent.teams\|EXPERIMENTAL_AGENT_TEAMS\|teammate' crates/` 無命中；README 總表無對應列；REQ-035/084/071/140 皆非此功能）。
**Scope:** 請 PM 審閱並裁決：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-158-agent-teams.md` — 啟用（env `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`，僅互動模式）、teammate 模型選擇順序（spawn prompt → definition `model` → `CLAUDE_CODE_SUBAGENT_MODEL`≠inherit → lead 模型；`_FORCE=1` 改寫）、`availableModels` 白名單降級、in-process/split-pane 顯示與 `teammateMode`、權限繼承（lead 模式；`dontAsk`→Manual；in-process vs split-pane `--allowedTools` 不傳入、`--tools`/`--disallowedTools` v2.1.309+ 傳入）、共享任務清單、mailbox 驗證、hooks 品質閘門、生命週期（無 resume、無巢狀、每會話一 team、mailbox/tasks 目錄語意）、`subagentPromptCacheTtl` 5m/1h 桶、成本線性成長。
2. **里程碑建議 M3（實驗性）；OQ-1（ommd UI 承載面：in-process agent 面板 vs split-pane 支援）與 OQ-2（是否納入產品線、是否改用正式旗標而非 env）為紅線**；OQ-3～OQ-10 可隨實作收斂（subagent spawn 路徑合流、REQ-153 權限模式對映、mailbox/tasks 儲存位置、REQ-137 hook 語意整併、Task 工具前置、`/usage` 成本歸屬、fork/isolation 邊界）。
3. 本 REQ **無** moda 端點未知數（與 SA-156/SA-157 不同軸線：agent teams 是 orchestration 層，不依賴 Anthropic server tool 或 cache_control 行為）；但有「產品是否要做」的路線裁決點。

已 commit：`8e10452`（main；REQ-158 + README 總表 +1 列，156 rows／bad=[]／missing refs=[]；未改 backlog、未實作）。

**Steps:**
1. Read REQ-158 全文（含來源逐字引用）。
2. 裁決：(a) 是否立項與里程碑（建議 M3 experimental）；(b) OQ-1／OQ-2 紅線裁決（UI 承載面、是否納產品線）；(c) OQ-3～OQ-10 逐條裁決或維持開放；(d) 依賴是否指派 REQ-035/084/153/137/152/156 相關前置。
3. 若核准，登錄 backlog 並交 Lead 排程；回覆 SA 註記 SA 編號。

**Notes:** 與 SA-156/SA-157 不同：本 REQ 不設 Gate 1（無端點行為未知數），但實驗性＋產品路線疑義，PM 裁決前不得派工。與既有 REQ 邊界：REQ-035=subagent 單向委派（本 REQ=雙向+共享任務）、REQ-084=agent view、REQ-140=跨會話訊息、REQ-154=渲染層、REQ-153=權限矩陣、REQ-156=cache TTL 分桶（本 REQ FR-158-29 對齊）。若 PM 裁決「不納入產品線」，請註記理由，SA 依裁決更新 README 總表（例如標註 Out of scope）或直接撤下該列。
