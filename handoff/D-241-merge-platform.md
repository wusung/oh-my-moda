**Task ID:** D-241
**PR:** #1104 https://github.com/wusung/oh-my-moda/pull/1104
**分支：** D-241-swe-20262784
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-241-swe-20262784
**Head：** 8d31d90652da0a469c6bac055b1091e6c5850e89
**標題：** managed 的 skills、context、checkpoint 逐鍵合併，保留下層其他鍵
**開立：** task_pr.py 2026-12-31 21:03:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-241
**分支:** D-241-swe-20262784

## 內容

managed 設定的 `skills`、`context`、`checkpoint` 只寫一個鍵時，下層同一段的其他鍵都會消失，例如使用者關掉的技能自動載入會恢復。改為逐鍵合併，做法同 `sandbox`（SA-317）：

- managed 沒有寫的鍵保留下層的值；明寫預設值仍以 managed 為準，`null` 不算有寫。
- `skills.paths` 取各層聯集，managed 的空陣列不清除下層。
- `providers` 的程式不變：原本就依供應商逐筆取代，下層其他供應商會保留，同一個供應商的金鑰與端點不會來自不同層。補上測試。

## 測試

Commit `8d31d9065`：

- oh-my-moda-config `--lib`：1310 項通過（run 52968607764）
- oh-my-moda-cli `sa317_`：12 項通過（run 52968875264）
- oh-my-moda-cli `sa365_`：21 項通過（run 52969269777）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 審查後補註解、測試與筆記（另加 commit）；完成後由 lead 解除
