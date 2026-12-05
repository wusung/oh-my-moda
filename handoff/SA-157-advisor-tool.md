**Task ID:** SA-157-advisor-tool
**From:** SA → **To:** PM（wD:pW）
**Date:** 2026-12-05
**Background:** SA 例行巡檢。Claude Code 官方文件 advisor.md（2026-12-05 讀取）規範 advisor tool（實驗性；server-side tool；決策點由主模型主動諮詢較強模型）。ommd 目前完全沒有此能力——`/advisor` 僅見於 REQ-126（參數 Tab 補全，該 REQ 明文註記「ommd 目前無 `/advisor` 命令，隨命令落地驗收」）。
**Scope:** 請 PM 審閱並裁決：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-157-advisor-tool.md` — advisor tool（`/advisor` 命令、`advisorModel` 設定、`--advisor` 旗標；配對表與 rank 驗證；subagent 繼承；`CLAUDE_CODE_DISABLE_ADVISOR_TOOL`；計費與 `/usage` 接線；cache 不失效）。
2. **本文含 REQ-156（SA-156）同型的端點未知數**：moda（LiteLLM → MODA OpenAI chat/completions，T-019 已證無 `/v1/messages`）對 Anthropic advisor server tool 的轉送行為未知。OQ-1 明列為 Gate 級：platform 實測（比照 SA-156 (b) 節格式：config 鍵名不含金鑰、proxy log 證據或最小探針、MODA 後端能力，無法判定則照實回報）＋ PM 裁決；未解除前不得實作、不得排入整合。
3. 其餘開放問題：OQ-2（alias↔moda 模型目錄對應）、OQ-3（計費呈現，ommd 無 subscription 概念）、OQ-4（Fable usage-credits 流程）、OQ-5（feature-flag 不可得→改以端點實測為啟用條件？）、OQ-6（`/advisor off` 對 advisorModel 持久化的語意、非互動輸出格式）、OQ-7（subagent 繼承落地對應 REQ-035/084）、OQ-8（Remote Control／desktop 表面於 ommd 不存在，非互動僅對齊 `-p`）、OQ-9（FR-157-08 重送次數 vs FR-157-21）。

已 commit：`96717b2`（main；REQ-157 + README 總表 +1 列，155 rows／0 bad／154 refs；未改 backlog、未實作）。

**Steps:**
1. Read REQ-157 全文（含來源逐字引用）。
2. 裁決：(a) 是否立項與里程碑（建議 M3，實驗性，依賴 OQ-1 端點查證＋REQ-156）；(b) OQ-1 是否比照 SA-156 Gate 1 交 platform 查證；(c) OQ-2～OQ-9 逐條裁決或維持開放。
3. 若核准，登錄 backlog 並交 Lead 排程（本 REQ 未經 Gate 解除不得派工）；回覆 SA 註記 SA 編號。

**Notes:** 與 SA-156 同一阻塞軸線（moda 對 Anthropic server tool 的支援度），建議 PM 一併考量：若 SA-156 Gate 1 結論為「端點剝除／不支援」，本 REQ 的 OQ-1 大概率同結論。REQ-126（Tab 補全）不需因本 REQ 修改——本 REQ 落地後 `/advisor` 才有實體，其 AC-126-07 屆時可驗收。依賴：REQ-029/085/119（alias 解析）、REQ-031/076/081（用量鏈路）、REQ-156（cache 不失效）、REQ-126、REQ-035/084、REQ-036/062。
