**Task ID:** D-331
**PR:** #1126 https://github.com/wusung/oh-my-moda/pull/1126
**分支：** D-331-swe-20262798
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-331-swe-20262798
**Head：** cb4220f19746210bf0cff54533ca61a7302ed1f6
**標題：** D-331: 子代理巢狀上限只接受純數字
**開立：** task_pr.py 2027-01-01 00:03:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-331
**分支:** D-331-swe-20262798

`CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 只接受純數字（REQ-332 FR-332-26）。先前 `+2` 會被當成 2；現在帶正負號的值視為無效，使用預設上限 3。使用說明一併更正。

## 測試

Commit `cb4220f19`：

- oh-my-moda-agent `depth`：2 項通過（run 52994962208）
- oh-my-moda-cli `d331_`：8 項通過（run 52995286412）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1126 58552ac3f3cd22b37fb4e9be3ef768eb6f846f63（pr_merge.py）
