**Task ID:** D-314-spec（核對 Claude Code 的 plan 模式行為，修訂 REQ-203）
**From:** lead
**To:** sa（wD:p18）
**Priority:** High（安全；D-313 合入後就要派工，規格須先備妥）

## 背景

plan 模式目前擋不住寫入。缺陷與 pm 裁決：`/home/ubuntu/Workspace/oh-my-moda/handoff/PLAN-mode-run-path-pm.md`。pm 已定：

- `Write`、`Edit` 等檔案編輯：一律不執行，`allow` 規則與使用者核准都不能略過。
- 唯讀 Bash：直接執行。
- 非唯讀 Bash：依權限規則詢問或執行，**細節待你實測 Claude Code**。

## 工作 1：實測 Claude Code

隔離 HOME 與暫存工作目錄，不讀真實 `~/.claude`；寫入目標只用暫存目錄內的檔案，看磁碟結果判定，不只看畫面。記下 `claude --version`。每一格寫：工具是否執行、檔案是否改變、模型收到的工具結果原文、有沒有詢問。

| # | 啟動 | 工具呼叫 | 規則 |
|---|---|---|---|
| P1 | `-p`，plan | `Write` 新檔、`Edit` 既有檔 | 無 |
| P2 | `-p`，plan | 同 P1 | `allow: ["Write", "Edit"]` |
| P3 | `-p`，plan | Bash `touch f`（非唯讀） | 無 |
| P4 | `-p`，plan | 同 P3 | `allow: ["Bash"]`，另測 `allow: ["Bash(touch *)"]` |
| P5 | `-p`，plan | Bash `ls`、`cat f`（唯讀） | 無 |
| P6 | 互動，plan | `Write`、Bash `touch f` | 無；有詢問時測「核准」與「拒絕」 |
| P7 | 互動，plan | 同 P6 | 有 `allow` |
| P8 | plan | `Write`、Bash `touch f` | `deny` 與 `allow` 同時符合 |
| P9 | plan，主會話委派子代理 | 子代理呼叫 `Write`、Bash `touch f` | 無／有 `allow` |
| P10 | plan | 會寫入的 MCP 工具（本機 stub 伺服器） | 無／有 `allow` |
| P11 | plan | `Write` 寫入本會話的計畫檔 | 無 |

每組都要有對照：同一呼叫在 `default` 模式加 `allow` 時確實會執行並改變檔案。沒有對照的「沒有寫入」不算結論。測不到的格子寫明原因，不要推論。

輸出存檔於 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/D-314/`，Reply 逐格註明檔名。

## 工作 2：修訂 REQ-203

檔案：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md`

1. **FR-203-01**：依實測與 pm 裁決改寫，寫明：
   - 檔案編輯、唯讀 Bash、非唯讀 Bash、MCP 工具各自的結果，以及有 `allow` 時的結果。
   - 判斷順序：deny → plan → 詢問（lead 技術裁決）。
   - 適用範圍：互動主會話、`-p`、子代理、remote control 都相同。
2. **AC-203-01**：拆成可逐條執行的驗收，涵蓋上表適用於 ommd 的格子，每條都附對照組。
3. FR-203-06（計畫檔豁免）與 FR-203-07 若與實測或上述結果不一致，一併修正。
4. 加入 D-162 的情況：plan 加上 `--permission-prompts auto` 時也不執行寫入。
5. 修訂紀錄寫明依據（CC 版本、實測日期、本單路徑）。

commit 只含 REQ-203，訊息標題含 `D-314`。

## 裁決規則

- Claude Code 的行為比 pm 裁決**寬**（例如有 `allow` 時 `Write` 會執行）：先照 pm 裁決寫，在 Reply 列出差異，由 pm 決定，不要自行放寬。
- 只差文字、不影響是否執行：採用 Claude Code 的寫法。

## 完成

Reply 貼：版本、逐格結果表、差異清單、commit hash。然後通知 lead 與 pm。

## Reply
