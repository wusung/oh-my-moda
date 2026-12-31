**Task ID:** SA-394
**PR:** #1093 https://github.com/wusung/oh-my-moda/pull/1093
**分支：** SA-394-swe-20262766
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-394-swe-20262766
**Head：** f84865252799e4895abea76c5bd71294272e06e8
**標題：** 代理定義的 Stop hook 在子代理結束時執行
**開立：** task_pr.py 2026-12-31 18:24:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-394
**分支:** SA-394-swe-20262766

## 改動

代理定義 `hooks` 的 `Stop` 以前只警告、不執行；現在於該子代理結束時以 `SubagentStop` 執行（REQ-332，與 Claude Code 相同）。

- 結束碼 2 可讓子代理繼續，連續上限 8 次；原因只給子代理。
- 不看 `matcher`。
- 以 `--agent` 作為主會話時維持 `Stop`。
- `disableAllHooks`、`allowManagedHooksOnly` 與資料夾信任照樣適用。
- 設定檔的 `Stop` 仍不對子代理結束執行。

## 測試改動

刪除 `sa392_stop_hooks_only_warn`：它驗證「只警告、不執行」的舊行為，由 `sa394_runs_as_subagent_stop` 取代。

## 測試

Commit `f84865252`：

- oh-my-moda-cli `sa394_`：10 項通過（run 52945891551）
- oh-my-moda-cli `sa392_`：11 項通過（run 52946134785）
- oh-my-moda-cli `sa346_`：115 項通過（run 52946412859）
- oh-my-moda-cli `d202_`：26 項通過（run 52946779927）
- oh-my-moda-hooks `--lib`：215 項通過（run 52947075649）
- oh-my-moda-agent `--lib`：1646 項通過（run 52947290235）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1093 4b96640240ff69c0e74decde0480fa0711ca2723（pr_merge.py）
