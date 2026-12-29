**Task ID:** D-202
**PR:** #999 https://github.com/wusung/oh-my-moda/pull/999
**分支：** D-202-swe-20262647
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-20262647
**Head：** b2d60cac8d966bbb70b24d98baee9a05506c59e9
**標題：** Stop hook 的決策與 -p 輸出照 Claude Code（第 1 部分）
**開立：** task_pr.py 2026-12-30 02:50:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-202 第 1 部分，REQ-004 FR-004-11～13、15）

`Stop` hook 的行為改為與 Claude Code 相同：

- 執行全部 `Stop` hook 再合併結果；`continue: false` 優先於其他 hook 的任何結果。
- `block`、exit 2 與 `additionalContext` 都會繼續對話，理由或內容送給模型並寫入會話紀錄。
- hook 輸入新增 `stop_hook_active` 與 `last_assistant_message`。
- 最多連續繼續 8 次（原為 2 次），可用 `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` 或 `OMMD_STOP_HOOK_BLOCK_CAP` 調整。

## 行為變更（需列入 v0.12.0 changelog）

- `block` 的 JSON 前後夾雜其他文字時不再採用，每個 hook 每個會話警告一次。請改寫到 stderr，或改用 exit 2。
- `-p` 因 `block` 或 exit 2 繼續時，只輸出之後的回答。
- `-p` 遇到 `continue: false` 搭配 `block` 或 exit 2 時不輸出回答，結束碼 0，並在 stderr 說明。

說明在 `docs/usage.md`「Stop hook 的決策」。

## 不在本 PR（第 2 部分）

`PreToolUse` 的 `additionalContext`（FR-004-14、AC-004-10）。

## 測試（GitHub Actions）

- hooks 單元測試：`stop`、`hook::`、`http::`
- agent 單元測試：`stop_hook`、`system_reminder`、`loop_::`
- cli 整合測試：`d202_`、`boot3_`、`sa341_`、`d209_`、`sa311_`、`sa348_`、`d201_`、`d214_`、`d217_`、`sa133_`

以上全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #999 0b6f0b47a6a5e417d5a6f8876a357cabdc4716ff（pr_merge.py）
