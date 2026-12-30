**Task ID:** SA-171
**PR:** #1048 https://github.com/wusung/oh-my-moda/pull/1048
**分支：** SA-171-swe-20262706
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-171-swe-20262706
**Head：** 8845b72d8c7f23f3f281c5513a689cc6fadddb16
**標題：** -p 的 JSON 輸出列出被拒絕的工具呼叫
**開立：** task_pr.py 2026-12-30 22:17:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-171：`-p` 的 JSON 輸出列出被拒絕的工具呼叫（REQ-171）。

行為變更：
- `--output-format json` 與 `stream-json` 的 `result` 新增 `permission_denials` 陣列，列出該回合被拒絕的呼叫；沒有拒絕時為 `[]`。
- `stream-json` 在拒絕當時另外輸出 `system`／`permission_denied` 事件。以 `result` 的陣列為準。
- `decision_reason_type` 為 `permission_gate`、`hook`、`user_prompt` 或 `default_deny`。
- 子代理的拒絕也列入主會話的 `result`；`--input-format stream-json` 的每個回合分開計。
- `tool_input` 是模型原本的參數，不遮蔽，可能含命令中的 token。
- `--output-format text` 不變。

測試（GitHub Actions）：
- oh-my-moda-agent `--lib` 1450 項通過（run 52762152645，commit `65ef2f0a1`；之後只改 CLI 的測試與文件）
- 以下為 oh-my-moda-cli，commit `2c4033f9c`：
  - `sa171_` 7 項通過（run 52764201871）
  - `sa012_` 16 項通過（run 52764635519）
  - `sa031_` 27 項通過（run 52765030506）
  - `sa039_` 5 項通過（run 52765460101）
  - `sa043_` 11 項通過（run 52765890819）
  - `d196_` 49 項通過（run 52766316097）
  - `json_schema` 11 項通過（run 52766745092）

`docs/usage.md` 已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1048 1b434768916518d762568b26c1e03941ff771254（pr_merge.py）
