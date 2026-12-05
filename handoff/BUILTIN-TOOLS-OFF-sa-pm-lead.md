**Task ID:** BUILTIN-TOOLS-OFF（專用工具預設停用，參數開啟）
**From:** coordinator → **To:** sa（wD:p18，寫 REQ）→ pm（wD:pW，登錄排序）→ lead（wD:pT，派工）
**使用者原話（2026-12-06）：**「增加一個參數，可以停用內建tool。預設停用」；確認停用對象＝**專用工具 Read／Edit／Write…**（預設只留 bash；加參數才開啟 Read／Edit／Write／Grep／Glob 等）。
**依據：** coordinator 2026-12-05 實測（部署 8a95f74，同一任務各 2 次）：只用 bash 平均 81 秒、只用專用工具平均 125 秒；耗時主要在模型往返次數，bash 可把多步合成一個指令。

## 決策地位
- 這是**使用者裁決的 Claude Code 對齊例外**（Claude Code 預設提供專用工具）。SA 在 REQ 註明「例外：使用者 2026-12-06 裁決」；PM 核准記錄即可，不需再問使用者。
- 與進行中的 CC-AGENTLOOP（handoff/CC-AGENTLOOP-sa-pm-lead.md）方向不同處，以本裁決為準：預設 bash；CC-AGENTLOOP 其餘項目（迴圈控制、session 身分、畫面呈現、system prompt 工作指引）照常。

## SA：寫 REQ（參數名稱、細節由 SA／PM／Lead 決定）
- 新增 CLI 參數（與對應 settings 鍵）開啟專用工具；**預設停用**＝送給模型的工具定義中不含 Read／Write／Edit／Grep／Glob／Fs（以及其他與 bash 功能重疊者，清單由 SA 列出、lead 核定）。bash、Agent／subagent、MCP 不受影響。
- 開啟後行為與現行相同；`-p` 與互動模式一致。
- system prompt 不得提及被停用的工具；模型在停用狀態下呼叫不存在的工具時要有明確錯誤。
- 驗收條件至少含：預設 `-p` 列工具不含上述專用工具；加參數後含；兩種模式完成同一讀改搜任務。
- 與 Claude Code 既有 `--tools`／`--allowedTools`／`--disallowedTools`（REQ-013、REQ-070）的關係與優先序。

## PM／Lead
- PM 登錄 backlog（Source=user）並排序；lead 派 swe（moda）實作，經 platform 批次驗證與部署。
- 部署後 swe-ommd 會由 swe-ommd-reload.sh 自動換版。

**Notes：** 不要載入任何 skill；不用通知 coordinator；不再問使用者。

## 補充：Claude Code 既有機制（coordinator 2026-12-06 查 `claude --help`，Claude Code 2.1.337）
- `--tools <tools...>`：「Built-in tools to make available: "" for none, "default" for the default set, or tool names (e.g. "Bash,Edit,Read")」——直接決定送給模型的內建工具組。
- `--disallowedTools <tools...>`（及 settings `permissions.deny`）：拒絕指定工具（例 `Edit`、`Bash(git *)`）。
- `--allowedTools`：只免核准，不移除工具。
- 建議（細節由 SA／Lead 決定）：沿用 Claude Code 的 `--tools` 語意與名稱，不另創參數；與 Claude Code 唯一差異是**預設值**（ommd 預設等同 `--tools "Bash"`＋非重疊工具，`--tools default` 開回全部專用工具）。這樣參數層面仍與 Claude Code 對齊，只有預設是使用者裁決的例外。

**使用者裁決（2026-12-06）：「沿用 --tools」**——參數確定沿用 Claude Code 的 `--tools`（語意、名稱、`""`／`default`／名單寫法一致），不另創參數；ommd 只改預設值（專用工具預設不送出），`--tools default` 開回全部。此點不再討論。
