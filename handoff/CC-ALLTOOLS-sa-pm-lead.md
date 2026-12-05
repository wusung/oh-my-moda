**Task ID:** CC-ALLTOOLS（實作 Claude Code 全部工具）
**From:** coordinator → **To:** sa（wD:p18，主責盤點與 REQ）→ pm（wD:pW，登錄排序）→ lead（wD:pT，拆單派工）
**使用者原話（2026-12-06）：**「要實作所有 claude code 工具，讓 sa 去查 cc 提供了哪些，讓 lead/pm 去處理」

## SA：盤點 Claude Code 提供的全部工具
1. 來源：Claude Code 官方文件（工具清單、settings 的工具名稱、`--tools`／permissions 規則中可用的工具名）、`claude --help`（本機 2.1.337），以及你自身（moda＝Claude Code）可用的內建工具定義。每個工具註明來源 URL 或「自身工具定義」。
2. 每個工具記錄：名稱、用途、參數 schema（名稱／型別／必填／預設）、關鍵行為與錯誤處理、權限分類（是否需核准、規則語法如 `Bash(git *)`、`Edit(path)`）、是否受 `--tools` 控制、平台限制（例 PowerShell 只在 Windows）。
3. 對照 ommd 現況（REQ-001、REQ-016、REQ-013、REQ-070 及 backlog 對應項；qa 正在跑的 handoff/TOOLS-PARITY-qa.md 會產出 docs/bootstrap/tools-parity-<hash>.md 實測差距，可合併引用）：已有且一致／已有但不一致／缺少。
4. 產出：`oh-my-moda/docs/requirements/sa/REQ-<新號>-cc-all-tools.md`（總表＋每個缺口的 FR／AC，可再拆子 REQ），交 PM。
5. 與既有裁決的關係：專用工具**預設停用、以 `--tools` 開啟**（使用者 2026-12-06，handoff/BUILTIN-TOOLS-OFF-sa-pm-lead.md）照舊；本項是「工具本身要齊全且行為對齊」，開啟後與 Claude Code 一致。

## PM：登錄與排序
- 依 SA 總表登錄 backlog（Source=user），每個工具或一組工具一列，排序由 PM 決定（可先排 swe 日常必需：Read／Edit／Write／Grep／Glob／Bash 的行為對齊）。

## Lead：拆單派工
- 依 PM 排序拆成可獨立合併的任務（一張交接單一個 Task ID、≤7 步），派 swe（moda 的 swe-N；swe-ommd 可接低風險項由 lead 決定），經 platform 批次驗證與部署。

**Notes：** 需求／技術細節由 SA／PM／Lead 自行決定，不問使用者；不用通知 coordinator；不要載入任何 skill。
