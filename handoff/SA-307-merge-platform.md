**Task ID:** SA-307
**PR:** #1006 https://github.com/wusung/oh-my-moda/pull/1006
**分支：** SA-307-swe-20262654
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-307-swe-20262654
**Head：** 2ef0f969fe4675d2599cf06f48267eda443848b7
**標題：** 權限模式的舊寫法印警告，無效值以 exit 1 結束
**開立：** task_pr.py 2026-12-30 04:11:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-307 第 1 批，REQ-289 FR-289-01、04、OQ-1、OQ-2）

權限模式的舊寫法照常生效，但會警告並附正式寫法；之後的版本會移除。

- 命令列：`--permission-mode` 的 `accept` 與大小寫不符的值（例如 `Manual`），在 stderr 印一行警告。
- 設定檔：舊鍵 `permissions.mode` 與舊值（例如 `BypassPermissions`），每個檔案警告一行，managed 設定也適用。
- 命令列的值無效時以 exit 1 結束，訊息與 Claude Code 相同；之前是 exit 2。
- `manual` 等同 `default`，是正式寫法，不警告。

## 行為變更（需列入 v0.12.0 changelog）

- 使用上述舊寫法時，stderr 多一行警告。
- `--permission-mode` 無效值的結束碼由 2 改為 1。
- `accept` 改為 `acceptEdits` 的別名；兩者的放行規則原本就相同，只有顯示的名稱改變。

## 不在本 PR

- 設定檔的值無效時只退回該鍵，以及 `ommd doctor` 列出可用的值（FR-289-02、AC-289-03）：第 2 批。目前維持整個 `permissions` 區段解析失敗、權限相關呼叫一律拒絕。
- stream-json `init` 事件的 `permissionMode`：ommd 尚無此事件，屬 SA-031。

## 測試（GitHub Actions）

- config：`--lib permission`、`--lib settings`、`sa307_`、`d058_`、`d117_`、`permission_gate`
- agent：`--lib permission_mode`、`--lib subagent`
- cli：`sa307_`、`d058_`、`d057_`、`d117_`、`d161_`、`sa381_`、`sa173_`、`sa043_`、`sa133_`、`sa203_`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1006 378028b3d69f2bdfd0ed3be2af148a9d9b8a47d6（pr_merge.py）
