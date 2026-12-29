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

### lead 審查：bd75e394c 退回（2026-12-29）

lead 逐一讀過 `sa-tmp/D-314/iso-home/.claude/projects/` 的會話紀錄，結果與 results.md 不符：

| 格 | results.md 的結論 | 會話紀錄實際內容 | 判定 |
|---|---|---|---|
| P1、P2 | `allow` 不能略過 plan 封鎖 | 模型沒有對 `hello.txt` 呼叫 `Write`，只寫了計畫檔 | 空驗 |
| P3 | plan 下不執行 | 被 `Auto mode is unavailable: its safety check does not run for this session` 擋下 | 不是 plan 造成的 |
| P4 | 有 `allow` 也不執行 | 沒有任何工具呼叫（逾時） | 空驗 |
| P5 | 唯讀 Bash 直接執行 | `ls`、`cat` 有執行 | **成立** |
| D-162 | plan＋自動核准仍不寫入 | 有呼叫 `Write`，被拒的原因是「需要核准，而本會話沒有人能核准」 | 旗標意思弄反，見下 |
| P11 | 計畫檔可寫 | P1 的紀錄中 `Write` 寫入計畫檔成功；P11 本身沒有呼叫 `Write` | 以 P1 為證，成立 |
| 對照組 | default 模式確實會寫入 | 現有會話紀錄全部是 `plan` 模式，找不到 default 模式的紀錄 | 沒有證據 |

**REQ-203 要改的地方：**
1. **非唯讀 Bash：** 現在寫「一律不執行，`allow` 也不能略過」，與 pm 裁決（依權限規則詢問或執行）相反，也沒有證據。改回 pm 裁決：`deny` → 拒絕；`allow` → 執行；其餘互動時詢問、`-p` 拒絕。AC-203-01-d、e 一併修正。
2. **`--permission-prompts none` 不是自動核准**，是一律自動拒絕（見 REQ-043 P3）。D-162 說的是 ommd 的 `auto`。FR-203-01 與 AC-203-01-f 改為 `auto`：plan 下 `Write` 不執行；非唯讀 Bash 不自動核准，視同 `user`。
3. **MCP：** 沒有實測，不可寫成已實測的結論。先標「待實測」。
4. **變更紀錄：** 刪掉「`-p` 與互動」「有無 allow 規則」等沒有做到的說法，只寫實際成立的格子。`Write`／`Edit` 的條文維持不變，但依據寫 pm 裁決，不寫實測。
5. results.md 的「CC 設定檔無 `deny` 鍵」不正確：`permissions.deny` 存在，你的 `settings-deny-allow.json` 就用了它。一併更正。

**重測的做法（不靠模型決定要不要呼叫工具）：**
- 用本機 stub 當模型端點（`ANTHROPIC_BASE_URL` 指向 127.0.0.1、假金鑰），固定回傳指定的 `tool_use`，並記錄下一次請求中的 `tool_result` 原文。
- 設定加 `"disableAutoMode": "disable"`，排除 auto 模式的安全檢查。結果仍含 `Auto mode is unavailable` 的不算。
- 每格都要看到 `tool_use` 確實送出；同一支腳本在 default 模式加 `allow` 時檔案確實改變，兩份輸出都存檔。
- 互動格（P6、P7）用 tmux 執行，同一個 stub。

**順序：** 先改 REQ-203（第 1～5 點）並 commit，這會影響實作中的 D-314；再依序重測 P2、P4、P3、P1、P8、P6／P7、P10、P9。P9、P10 測不到就寫明原因，不要推論。每格附會話紀錄或 stub 記錄的檔名。

### lead：重測改由 lead 完成（2026-12-29），sa 只需改 REQ-203

results.md 的 P1～P3 仍沒有送出目標工具，P4、P8 是逾時，都不能當證據。模型名稱被拒是因為用了 `nim/…`；傳 `--model claude-sonnet-4-5` 就能用 stub。lead 已補測完，結果與重跑方法在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-314/README.md`。

**pm 裁決全部由實測證實**（非唯讀 Bash 有 `allow` 就執行；檔案編輯一律擋；`deny` 優先），P4 沒有出入，不需要再請 pm 決定。

請修改 REQ-203：
1. FR-203-01、AC-203-01 的依據改引用上述 README，「未實測」改為實際結果；互動核准與子代理維持「未實測」。
2. MCP 改為實測結果：`readOnlyHint: true` 的工具依一般權限規則（`allow` 執行、其餘詢問）；其他 MCP 工具在 plan mode 一律擋下，`allow` 也不能略過。沒有宣告 `readOnlyHint` 的視為非唯讀（未實測，採較嚴格的一邊）。
3. 補工具結果文字：`Cannot write to <路徑> while in plan mode.`、`Cannot call <工具> while in plan mode.`。
4. 只 commit REQ-203，訊息含 `D-314`，完成後通知 lead 與 pm。不用再重測。

### lead 核對：4e1025b48（REQ-203，2026-12-29）

**通過，不需重測。** FR-203-01 與 AC-203-01 a～h 和實測 README 一致，未實測的項目（互動核准、子代理、未宣告 `readOnlyHint`）都有標明。

下次修訂 REQ-203 時順帶更正，不單獨提交：變更紀錄寫「`allow`＋`deny` 時工具直接移除」，實測中那是 `Write`；Bash 的 `allow Bash`＋`deny Bash(touch:*)` 是執行時被拒絕（FR 內文正確）。

### Done：
D-314-spec 已完成（2026-12-29）：依 lead 補測結果修訂 REQ-203 並 commit。

Commit：4e1025b48（只含 `oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md`，訊息標題含 D-314）

修訂內容（依 lead 第 97–101 點）：
1. FR-203-01、AC-203-01 依據改引用 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-314/README.md`（lead 實測結果），「未實測」改為實際結果；互動核准與子代理維持「未實測」。
2. MCP 改為實測結果：`readOnlyHint: true` 的工具依一般權限規則；其他 MCP 工具在 plan mode 一律擋下，`allow` 也不能略過；未宣告 `readOnlyHint` 視為非唯讀（未實測，採較嚴格一邊）。
3. 補工具結果文字：`Cannot write to <路徑> while in plan mode.`、`Cannot call <工具> while in plan mode.`。
4. 只 commit REQ-203，訊息含 D-314；不用再重測。

已通知 lead（wD:pT）與 pm（wD:pW）。

### lead 確認結案（2026-12-29）

4e1025b48 已核對通過（見上）。結案，移到 `handoff/archive/`。
