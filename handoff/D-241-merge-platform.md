**Task ID:** D-241
**PR:** #1104 https://github.com/wusung/oh-my-moda/pull/1104
**分支：** D-241-swe-20262784
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-241-swe-20262784
**Head：** 49d7b77c1c8e4e1cab514f361c43aaca7b5a7462
**標題：** managed 的 skills、context、checkpoint 逐鍵合併，保留下層其他鍵
**開立：** task_pr.py 2026-12-31 21:30:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-241
**分支:** D-241-swe-20262784

## 內容

managed 設定的 `skills`、`context`、`checkpoint` 只寫一個鍵時，下層同一段的其他鍵都會消失，例如使用者關掉的技能自動載入會恢復。改為逐鍵合併，做法同 `sandbox`（SA-317）：

- managed 沒有寫的鍵保留下層的值；明寫預設值仍以 managed 為準，`null` 不算有寫。
- `skills.paths` 取各層聯集，managed 的空陣列不清除下層。
- `providers` 的程式不變：原本就依供應商逐筆取代，下層其他供應商會保留，同一個供應商的金鑰與端點不會來自不同層。補上測試。

## 測試

Commit `49d7b77c1`：

- oh-my-moda-config `--lib`：1310 項通過（run 52972401645）
- oh-my-moda-cli `sa317_`：12 項通過（run 52972789926）
- oh-my-moda-cli `sa365_`：21 項通過（run 52973136860）

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1104 cdb94e9fe518c8be69373b633f80535101ed82d2（pr_merge.py）
