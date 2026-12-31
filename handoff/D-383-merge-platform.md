**Task ID:** D-383
**PR:** #1136 https://github.com/wusung/oh-my-moda/pull/1136
**分支：** D-383-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775
**Head：** baf753e7102bb2144817e64e8b1898a1927d5dc5
**標題：** 未受信任資料夾的專案技能不得自行放行命令
**開立：** task_pr.py 2027-01-01 01:57:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-383
**分支:** D-383-swe-20262775

未受信任資料夾的專案技能，不能再用自己的 `allowed-tools` 放行內嵌命令（安全修正）。

- 以前在未受信任的資料夾執行 `ommd -p /技能`，專案技能的 `allowed-tools` 會直接放行它自己的內嵌命令。
- 現在專案技能與 `.claude/commands` 的 `allowed-tools`，只在資料夾本身受信任時計入；只由上層資料夾取得信任不算。
- 使用者層與內建技能、使用者設定的 allow 規則不受影響。
- 比 Claude Code 嚴格，依 REQ-410 FR-410-03。

## 測試

Commit `1ce362730`（之後只併入 main，修正 main 帶來的 lint 錯誤；完整測試以本 PR 的 CI 為準）：

- oh-my-moda-agent `--lib`：1724 項通過（run 53004930630）
- oh-my-moda-cli `d383_`：5 項通過（run 53005399063）
- oh-my-moda-cli `sa331_`：12 項通過（run 53006050772）
- oh-my-moda-cli `sa318_`：38 項通過（run 53006735798）
- oh-my-moda-cli `sa390_`：13 項通過（run 53007364697）
- oh-my-moda-cli `d103_`：29 項通過（run 53010751830）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
