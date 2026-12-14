**Task ID:** SA-217
**PR:** #117 https://github.com/wusung/oh-my-moda/pull/117
**分支：** SA-217-swe-20261315
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315
**Head：** d9b8176d2e91446a894a1253969cb09b6f8fdd83
**標題：** SA-217 agent-prompt 子命令 (REQ-217)
**開立：** task_pr.py 2026-12-14 05:46:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-217
Branch: SA-217-swe-20261315
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-swe-20261315.md

Commits (main..HEAD):
d9b8176d SA-217: 實作 agent-prompt 子命令 (REQ-217)

Changed files:
- crates/oh-my-moda-cli/src/args.rs：將 AgentPromptArgs 改為位置參數 `<agent> <prompt>`（`agent-prompt <agent-name-or-label> <prompt>`），移除未使用的 --prompt/--label/--json。
- crates/oh-my-moda-cli/src/commands/agent_prompt.rs：重寫 run，依代理名稱精確比對（優先）或標籤（不區分大小寫子字串）解析目標代理；找不到則回錯誤並 exit 1；存在則 forward_subagent 發送提示詞並印出回應，不寫入主會話對話歷史；新增 resolve_agent 輔助函數。
- crates/oh-my-moda-cli/src/commands/agent_prompt/tests.rs：新增 resolve_agent 單元測試（精確名稱、不區分大小寫、標籤子字串、未找到、歧義、空字串）。

Acceptance Criteria (REQ-217):
- AC-217-01: `ommd agent-prompt reviewer "..."` 顯示 reviewer 代理回應（假設 reviewer 已載入）。
- AC-217-02: `ommd agent-prompt nonexistent "test"` 回錯誤訊息表明代理不存在。
- AC-217-03: 回應不加入 ommd memory 或主會話對話歷史（使用獨立的 throwaway Agent 執行）。
- AC-217-04: 支援代理名稱與標籤兩種指定方式。
- AC-217-05: cargo test --workspace 全綠（由 GitHub Actions 判定；本機不編譯）。

本機不編譯、不跑 cargo test，由 GitHub Actions cargo test --workspace 判定。
