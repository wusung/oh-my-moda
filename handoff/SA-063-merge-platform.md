**Task ID:** SA-063
**PR:** #1117 https://github.com/wusung/oh-my-moda/pull/1117
**分支：** SA-063-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20262788
**Head：** 4b624f4b20502bd039251c9046dca9995c47ed4f
**標題：** plugin uninstall 不再刪除使用者的技能目錄
**開立：** task_pr.py 2026-12-31 23:19:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-063
**分支:** SA-063-swe-20262788

## 問題
`ommd plugin uninstall <名稱>` 會刪除 `~/.claude/skills/<名稱>`，那是使用者自己的內容，不是安裝時寫入的。名稱沒有檢查：`plugin install ..@x` 會被接受，之後 `plugin uninstall ..` 會清空整個 `~/.claude`。

## 改動
- `plugin uninstall`（含 `--purge`）只移除安裝紀錄與 `~/.ommd/plugins/data/<id>/`，不再碰技能目錄；技能目錄存在時說明沒有刪除。
- `plugin install` 拒絕空名稱、`.`、`..`；純名稱與 `名稱@marketplace` 另外拒絕路徑分隔字元。
- `plugin install .` 改以實際目錄名稱登記，不再登記成 `.`。
- 使用說明更正。

## 測試
Commit `4b624f4b2`：

- oh-my-moda-cli `sa063_`：6 項通過（run 52987602311）
- oh-my-moda-cli `sa348_`：60 項通過（run 52987981770）
- oh-my-moda-cli `d266_`：10 項通過（run 52988345959）
- oh-my-moda-cli `d329_`：4 項通過（run 52988683453）
- oh-my-moda-cli `d276_`：14 項通過（run 52989021807）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
