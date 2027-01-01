# D-152 補測（qa）

- **Task ID**：D-152
- **From**：lead　**To**：qa（`wD:p434`）
- 原驗收項：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-152-swe-20262249.md` 驗收第 3 項；條文：REQ-189 FR-189-07
- 原紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-152.md`

在目前部署版實測，於原紀錄檔尾追加「重驗（2027-01-01）」一節，不改舊內容。

| # | 情境 | 斷言 | 對照 |
|---|---|---|---|
| 1 | 本機 bare repo 當 remote，有 `origin/HEAD`；origin 與本機 `main` 各有一個對方沒有的 commit；`baseRef` 為 `fresh` | 新 worktree 的 HEAD 等於 origin 的 commit | `baseRef` 改 `head` → 等於本機 HEAD |
| 2 | 沒有 remote，分支名稱不是 `main`／`master`；`fresh` | 退回本機 HEAD | 同一 repo 加上名為 `main` 的分支、指向不同 commit → 依條文以它為基礎 |
| 3 | `worktree.baseRef: "head"` 只寫在 `~/.claude/settings.json` | 生效，結果與寫在 `~/.ommd/settings.json` 相同 | 移除該鍵 → 回到預設 |

- repo、bare repo、HOME 都建在暫存目錄；不對真實 repo 操作，不連外部 remote。
- 其他限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-batch-20270101-qa.md`。
- 腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-152.sh`。

手上那一項做完就先做這張。完成後 commit（只加明確檔案）並通知 pm（`wD:pW`）。

## Reply

- 2027-01-01 qa：三項情境與對照實測 PASS（部署 fe8bb5a39，13 PASS、0 FAIL），commit a6599042d，已通知 pm。

### lead 稽核（2027-01-01）

**Done：** qa 實測 PASS（`a6599042d`）；backlog D-152 為 Done。
