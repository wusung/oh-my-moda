**Task ID:** D-168
**PR:** #1089 https://github.com/wusung/oh-my-moda/pull/1089
**分支：** D-168-swe-20262764
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-20262764
**Head：** 65be4fab296479f8c4512ee87122233ec9158ad3
**標題：** managed 設定檔未設 enforceAvailableModels 時視為 false
**開立：** task_pr.py 2026-12-31 17:31:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-168
**分支:** D-168-swe-20262764

## 改動

managed 設定檔存在但沒設 `enforceAvailableModels` 時，不再採用使用者或專案層的值，視為 `false`（REQ-175 AC-175-16，與 Claude Code 相同）。

| managed 設定檔 | `enforceAvailableModels` 的來源 |
|---|---|
| 不存在，或內容是 `{}` | 其他設定檔（不變） |
| 至少有一個鍵，有設這個鍵 | managed 的值（不變） |
| 至少有一個鍵，沒設這個鍵 | 視為 `false`；其他層有設時警告一次 |

`availableModels` 的合併規則不變。

## 行為變更

managed 設定檔有其他鍵、只在使用者或專案層設 `enforceAvailableModels: true` 的環境，更新後不再強制改道。要維持強制，請把這個鍵寫在 managed 設定檔。

## 測試

Commit `65be4fab2`：

- oh-my-moda-cli `d168_`：3 項通過（run 52939078005）
- oh-my-moda-cli `d166_`：7 項通過（run 52939347106）
- oh-my-moda-cli `sa177_`：11 項通過（run 52939636928）
- oh-my-moda-config `--lib`：1278 項通過（run 52939893680）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1089 8deb30efbb56c5685435703e4ac326c65aa36bcd（pr_merge.py）
