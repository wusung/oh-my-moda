**Task ID:** D-334
**PR:** #1042 https://github.com/wusung/oh-my-moda/pull/1042
**分支：** D-334-swe-20262703
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-334-swe-20262703
**Head：** 5dbf829a2260ba129caeb6ac5b42832171e3cfe5
**標題：** 會話紀錄每一行寫入時間戳
**開立：** task_pr.py 2026-12-30 18:21:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-334
分支: D-334-swe-20262703
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-334-swe-20262703
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/D-334-swe-20262703.md

## 問題

ommd 的會話紀錄（`<會話>.messages.jsonl`）沒有時間，無法量測每個工具花了多久。Claude Code 的每一行都有 `timestamp`。

## 行為變更

- 會話紀錄的每一行都寫入 `timestamp`，格式為 UTC、毫秒、`Z` 結尾，例如 `2026-12-30T09:35:10.123Z`，與 Claude Code 相同。
- 目標（`/goal`）事件維持原本的 Unix 秒數。
- 舊的紀錄沒有這個欄位，照常讀取。`--resume` 不改寫舊行，`--fork-session` 複製時保留原本的時間。
- 送給模型的內容不變。

## 改動

- `oh-my-moda-agent`：新增 `history/timestamp.rs`；`history.rs`、`history/request_usage.rs`、`history/compaction.rs` 寫檔前加上時間。
- `docs/usage.md`、`docs/notes/swe/D-334.md`。

## 測試（GitHub Actions，都在 `f0595dad4`；之後只有筆記檔的 commit）

| 範圍 | 結果 |
|---|---|
| `oh-my-moda-agent --lib` | 1391 過，0 失敗（run 52727149148） |
| `d334_` | 4 過，0 失敗（run 52727595914） |
| `d217_` | 13 過，0 失敗（run 52728011807） |
| `fork_session` | 6 過，0 失敗（run 52728357284） |
| `sa110_` | 2 過，0 失敗（run 52728760842） |
| `sa347_` | 66 過，0 失敗（run 52729064240） |

其餘測試由本 PR 的完整 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1042 f83617562c53b64e21a8c9a2e931265b0429e25b（pr_merge.py）
