**Task ID:** REQ-179（SA 規格，ID 由 SA 賦號）
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

**請 PM 吸收進 backlog**：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-179-effort.md`（commit cc66411）。README 總表已同步新增一列。

**內容摘要**：ommd 對齊 CC 推理強度控制——目前完全缺失（無 `--effort`、無 `CLAUDE_CODE_EFFORT_LEVEL`、settings 無 `effortLevel`／`modelSettings`／`maxEffortLevel`、`/effort` 不存在、Agent 工具 `effort` 參數驗證後即丟棄、請求 body 無 effort 欄位）。本 REQ 規格化：`effortLevel`（Any file）、`modelSettings.<model>.effortLevel`、跨檔最低上限 `maxEffortLevel`（含 per-model）、`--effort` 旗標、環境變數（env > flag > settings）、`/effort`（auto 清除、互動寫回 modelSettings）、effective 計算與上限套用時點、subagent effort 生效化、`--debug` 診斷行、NFR（無設定時請求 body 逐 byte 不變）。

**待 PM／Lead 裁決（見 REQ 開放問題）**：
- **OQ-1【阻塞】**moda 端點對 effort 的 wire 介面（`output_config.effort`？`thinking.budget_tokens`？moda 自訂欄位？）需 moda 平台確認；未裁決前僅能落地解析層，傳輸層以 feature flag 隔離，不得靜默丟棄。
- OQ-2：是否復刻 CC「user settings 對 Opus/Sonnet/Haiku 5.5／Fable 5.2+ 忽略 `effortLevel`」特例——建議不復刻，記錄為 CC 偏差。
- OQ-3：`modelSettings` 模型名 canonical 化深度（建議 alias 解析＋原名比對，與 REQ-177 共用 helper；不做 dated/`[1m]` 歸一）。
- OQ-4：`/effort` 寫回 settings 的檔案寫入路徑（沿用 ommd 既有 settings 寫入器）。
- OQ-5：`ultracode` 是否納入（建議另案）。
- OQ-6：`modelSettings.autoCompactWindow` 是否併入（建議併 REQ-176 或另案）。

**里程碑建議**：M4（與 REQ-178 同批候選）。**性質聲明**：本 REQ 僅為規格，不構成實作授權，未經 Lead 排程不得派工。

**回報**：請 PM 登錄 backlog（Source＝sa）、裁決里程碑與 OQ，並回覆吸收結果（commit／backlog 列）。
