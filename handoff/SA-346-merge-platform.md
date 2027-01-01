**Task ID:** SA-346
**PR:** #1122 https://github.com/wusung/oh-my-moda/pull/1122
**分支：** SA-346-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262788
**Head：** 3e8c675aacf3bc8b66b20b164776676a1d5fd6de
**標題：** 支援 SessionEnd hook
**開立：** task_pr.py 2026-12-31 23:44:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-346
**分支:** SA-346-swe-20262788

會話結束時執行 `SessionEnd` hook（REQ-309 FR-309-18），每個會話一次。

- `reason`：`clear`、`resume`、`prompt_input_exit`、`other`（`-p` 與 stream-json）。
- 預設時間預算 1.5 秒；hook 的 `timeout` 可提高，上限 60 秒；外掛 hook 不提高預算；`CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS` 直接取代預算。
- 不能擋下結束，不改變結束碼，輸出不採用；失敗與逾時只顯示原因。
- 互動模式切換會話時，按 Esc 終止 hook，仍照常切換。

還沒做：SIGTERM、SIGHUP 結束時執行。

## 測試

Commit `3e8c675aa`：

- oh-my-moda-hooks `--lib`：253 項通過（run 52987210078）
- oh-my-moda-config `--lib`：1329 項通過（run 52987589528）
- oh-my-moda-agent `--lib`：1668 項通過（run 52988046760）
- oh-my-moda-cli `--lib`：318 項通過（run 52988399439）
- oh-my-moda-cli `sa346_`：141 項通過（run 52988756204）
- oh-my-moda-cli `d201_`：9 項通過（run 52989131855）
- oh-my-moda-cli `sa191_`：11 項通過（run 52989443948）
- oh-my-moda-cli `d185_`：2 項通過（run 52989828642）
- oh-my-moda-cli `sa031_`：27 項通過（run 52990163646）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1122 cf347852d455f32b01466c33c877d06ebcb41b05（pr_merge.py）
