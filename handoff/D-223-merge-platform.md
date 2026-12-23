**Task ID:** D-223
**PR:** #728 https://github.com/wusung/oh-my-moda/pull/728
**分支：** D-223-swe-20262340
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-223-swe-20262340
**Head：** 682e0c39169c43e7f66df49af717c0beb2468e85
**標題：** D-223: Bash 檔案命令對應到 Read、Edit 規則的方式照 Claude Code
**開立：** task_pr.py 2026-12-23 21:26:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 檔案命令改照 Claude Code 對應到 `Read(路徑)`、`Edit(路徑)` 規則（REQ-298 FR-298-10「規則對應」、AC-298-53）。

**問題：** deny `Read(.env)` 會擋下 `cp .env.example .env`；反過來，deny `Edit(secret.txt)` 擋不住 `cp secret.txt new.txt`。

| 目標 | `Read(路徑)` | `Edit(路徑)` |
|---|---|---|
| 只寫入或刪除（`>`、`tee`、`touch`、`rm`、`mkdir`、`rmdir`、`sort -o`，`cp`、`mv`、硬連結的目的地） | 否 | 是 |
| `cp`、`mv` 的來源，`sed -i` 的目標 | 是 | 是 |
| 其他讀取來源、硬連結的來源 | 是 | 否 |
| `ln -s` | 不檢查 | 不檢查 |

- deny 與 ask 相同。檔案工具不變：deny `Read(路徑)` 仍擋 Write、Edit。
- 新增 `CommandUse`（讀／寫／兩者）表示每個目標適用的規則；路徑比對仍與檔案工具共用。
- **行為變更：** 只 deny `Read` 時，命令可以覆寫或刪除該檔；要防止修改，請同時 deny `Edit`。`docs/usage.md` 已寫明。
- 移除 `read_deny_also_blocks_writing`：它的斷言與新條文相反，兩個命令改由 `d223_bash_rule_mapping` 以新結果驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #728 a82234f4a9a1ca86fb9ca84a31e66a85e77b22f9（pr_merge.py）
