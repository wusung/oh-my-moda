**Task ID:** D-095
**PR:** #775 https://github.com/wusung/oh-my-moda/pull/775
**分支：** D-095-swe-20262381
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-095-swe-20262381
**Head：** 1e4d29b3249c095fdd7e11c027939cfae0d6384a
**標題：** D-095、D-144: 工具名稱規則對全部內建工具有效並支援 *，worktree 工具免權限
**開立：** task_pr.py 2026-12-24 16:25:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 內容

**D-095**
- 工具名稱與別名對照集中在 `config/src/tool_names.rs`，規則、`--allowed-tools`、`--disallowed-tools`、子代理 `tools` 清單與已知工具檢查共用。
- 四個 subagent 工具、`sendmessage`、`EnterWorktree` 的 deny、ask、allow 生效；裸名 deny `Agent` 一併停用四個 subagent 工具。
- worktree 工具依動作決定是否需要核准（REQ-189 FR-189-13）。進入 `.claude/worktrees/` 以外的 worktree 一律需要核准，allow 規則不能免除。

**D-144**
- deny、ask 的工具名稱支援 `*`，比對完整名稱；`"*"` 含 MCP 工具。
- allow 只接受 `mcp__<server>__` 之後的 `*`，其他寫法略過並警告。

## 行為變更
- 以前沒有作用的 deny、ask 規則開始生效。
- 建立 worktree、進入 `.claude/worktrees/` 內的 worktree 不再詢問。
- `dontAsk` 模式直接執行所有免權限工具。

## 審查重點
- 與 D-172 的合併：分類順序為 always_ask → 唯讀的 Bash 命令 → `requires_permission`；`is_read_rule` 改用共用名稱對照。
- `deny ["Re*"]` 與 `deny ["Read"]` 相同，不限制 Bash 的 `cat`（REQ-298 既有規定）。

## 測試
- 新測試：`d095_*`、`d144_*`。
- 併入 main 後執行全部 291 個測試執行檔：4377 項通過，1 項計時測試在高負載下失敗（`many_scripts_are_judged_quickly`），單獨重跑 3 次通過。
- `MODULE-LINT OK`。沒有在缺少 bwrap 的環境執行。
- 期待值有改變的既有測試與依據，列在交接單 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #775 5f3c1569e5cf5235e094cdbfaf246679ac0a6787（pr_merge.py）
