**Task ID:** SA-217
**PR:** #117 https://github.com/wusung/oh-my-moda/pull/117
**分支：** SA-217-swe-20261315
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315
**Head：** 69f3bad888b6a829263ac47b4df527a08c16cb6b
**標題：** SA-217 agent-prompt 子命令 (REQ-217)
**開立：** task_pr.py 2026-12-14 16:31:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-217
Branch: SA-217-swe-20261315
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315/oh-my-moda

Commits (main..HEAD):
69f3bad8 SA-217: 修正 agent-prompt 子命令兩處編譯錯誤，讓 cargo test --workspace 全綠（重推 PR #117）
13b063ff SA-217: 修正 agent_prompt 單元測試 filter_by_label 匯入路徑（CI 測試編譯擋下 PR #117）
d9b8176d SA-217: 實作 agent-prompt 子命令 (REQ-217)

本次修正與原因：
- crates/oh-my-moda-cli/src/commands/agent_prompt.rs：補上 `use oh_my_moda_agent::subagent::AgentType`（resolve_agent 簽名用到，main.rs 未重出）→ E0433；`filter_by_label(...).into_iter().collect::<Vec<&AgentType>>()` 改為綁定後 `.iter().collect()`（owned item 不能 collect 進引用向量）→ E0277/E0716。
- crates/oh-my-moda-cli/src/commands/agent_prompt/tests.rs：test_filter_by_label_still_works 的 "view" 同時符合 reviewer 與 security-reviewer，改為期望 len()==2（任務自建測試，此前因編譯錯誤未執行）。
- docs/notes/swe/SA-217.md：補寫 2026-12-14 swe-20261331 筆記（結果、根因、教訓）。

驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 在 worktree 內皆全綠（CI 仍為最終判定）。

Acceptance Criteria (REQ-217):
- AC-217-01: ommd agent-prompt reviewer "..." 顯示 reviewer 代理回應（假設 reviewer 已載入）。
- AC-217-02: ommd agent-prompt nonexistent "test" 回錯誤訊息表明代理不存在。
- AC-217-03: 回應不加入 ommd memory 或主會話對話歷史（使用獨立的 throwaway Agent 執行）。
- AC-217-04: 支援代理名稱與標籤兩種指定方式。
- AC-217-05: cargo test --workspace 全綠（由 GitHub Actions 判定；本機已通過）。

**已合入：** PR #117 8460aa6d776707c8304b441d6bc9786a102cf4d7（pr_merge.py）
