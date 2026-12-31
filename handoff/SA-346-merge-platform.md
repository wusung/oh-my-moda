**Task ID:** SA-346
**PR:** #1085 https://github.com/wusung/oh-my-moda/pull/1085
**分支：** SA-346-swe-20262755
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262755
**Head：** 273768e8c2f4397c7210fde8fd25727ba7d38f53
**標題：** 子代理結束時執行 SubagentStop hook
**開立：** task_pr.py 2026-12-31 15:56:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-346
**分支:** SA-346-swe-20262755

## 改動

子代理結束時執行 `SubagentStop` hook（REQ-309 FR-309-19）。

- 輸入除了一般欄位，還有 `agent_id`、`agent_type`、`agent_transcript_path`、`last_assistant_message`、`stop_hook_active`。
- `matcher` 比對代理類型，規則與工具事件相同。
- `decision: "block"`、結束碼 2 或 `additionalContext` 會讓子代理繼續；連續阻擋達上限後放行並警告。`continue: false` 直接結束子代理，主會話照常進行。
- 子代理的請求失敗時不執行。

## 不相容變更

子代理結束時不再執行 `Stop`。原本用 `Stop` 處理子代理的設定要改用 `SubagentStop`；主會話的 `Stop` 不變。

## 測試

Commit `273768e8c`：

- oh-my-moda-cli `sa346_`：115 項通過（run 52925424015）
- oh-my-moda-cli `sa392_`：12 項通過（run 52925730969）
- oh-my-moda-cli `d202_`：26 項通過（run 52925971941）
- oh-my-moda-cli `d201_`：9 項通過（run 52926233699）
- oh-my-moda-hooks `--lib`：214 項通過（run 52926471296）
- oh-my-moda-config `--lib`：1269 項通過（run 52926660433）
- oh-my-moda-agent `--lib`：1638 項通過（run 52926969610）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1085 961b15258b4f02d8a4c1a3540945300ff6113911（pr_merge.py）
