**Task ID:** D-372
**PR:** #1141 https://github.com/wusung/oh-my-moda/pull/1141
**分支：** D-372-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-372-swe-20262792
**Head：** 5196815dd7b7fb6e3914945155345cf05e915ee4
**標題：** safe mode 保留 Skill 工具
**開立：** task_pr.py 2027-01-01 01:51:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-372
**分支:** D-372-swe-20262792

`--safe-mode` 保留 `Skill` 工具，與 Claude Code 相同（REQ-051 FR-051-10）。

- 使用者、專案、外掛的技能與自訂命令在 safe mode 一律視為不存在，內容不會送給模型。
- `--tools` 沒有列出 `Skill`，或使用 `--disable-slash-commands` 時，照舊移除工具。

## 測試

Commit `5196815dd`：

- oh-my-moda-agent `--lib`：1724 項通過（run 53005945612）
- oh-my-moda-cli `--lib`：318 項通過（run 53006721792）
- oh-my-moda-cli `d103_`：30 項通過（run 53007351526）
- oh-my-moda-cli `d174_`：24 項通過（run 53010906526）
- oh-my-moda-cli `safe_mode`：58 項通過（run 53011328549）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
