# 交接與派工

## 交接單
- 位置：`/home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-<slug>.md`（寫到 `oh-my-moda/handoff/` 會被擋）。推進器規則 11 每 5 分鐘自動 commit 頂層交接單。
- 一張一個 Task ID，Steps ≤ 7 步，超過就拆。
```
**Task ID:** <ID>
**From:** <角色>
**To:** <角色>
**Assignee:** <swe-N 或角色>
**Background:** <脈絡>
**Scope:** <範圍>
**Acceptance Criteria:** <可量測>
**Artifact Location:** <絕對路徑>
**Steps:**
1. Read <絕對路徑> offset N limit M
2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 1～3 行
3. Bash：cd <worktree>/oh-my-moda && cargo check --workspace 2>&1 | tail -5，貼真實輸出
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）

## Reply
```
- ❌ 「補完 daemon 功能並測試」（沒有 tool、路徑、證據）
- 寫明 worktree／分支的實際名稱（`git worktree list` 查）。

## 送出
```bash
ls <交接單絕對路徑>                      # 先確認存在
herdr pane list --workspace wD           # 目標 pane，不得是自己
herdr agent prompt <pane> "請執行 <交接單絕對路徑>"
```
ommd（swe-ommd）不被 herdr 辨識為 agent：`herdr pane send-text <pane> "<訊息>" && herdr pane send-keys <pane> enter`。

## 卡住的 agent（§7）
- 狀態 `blocked`：先 `herdr agent read <pane> --source recent-unwrapped --lines 60` 看對話框內容，不盲目回答；涉及權限或破壞性操作 → 問使用者。
- 迴圈、無進度、空 pane：esc 中斷 → 檢查損害 → 以交接單重派；單一實例重派兩次仍失敗 → 上報使用者。紀錄寫 `docs/coordination/incidents.md`。

## 收到交接單
1. Read AGENTS.md，Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. 每個動作都是真的 tool 呼叫；宣稱完成附真實輸出（`git log -1`、`git diff --stat`、prompt 回傳 JSON、`ls`）。
3. 不清楚 → `Needs Clarification` 列出缺什麼，不猜。
4. 主 tree commit：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<msg>" -- <自己的檔案>`；禁止 `add -A`／`add .`／`commit -a`。看到別人的改動：不提交、不 revert。
5. 結果只通知 lead 一次；coordinator 只收【回覆 coordinator】【上報使用者】【版本更新】。

## 上報使用者的條件
只有：權限、破壞性且不可逆（刪使用者資料、改寫歷史、碰遠端）、資源上限（實例數）、合約成本。需求範圍與技術細節由 PM／Lead 自己決定，不列「待使用者裁決」。
