**Task ID:** SA-217
**PR:** #117 https://github.com/wusung/oh-my-moda/pull/117
**分支：** SA-217-swe-20261315
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315
**Head：** 13b063ff8564651b1254ceadc0c140281e64b76a
**標題：** SA-217 agent-prompt 子命令 (REQ-217)
**開立：** task_pr.py 2026-12-14 11:56:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-217
Branch: SA-217-swe-20261315
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261315/oh-my-moda

Commits (main..HEAD):
13b063ff SA-217: 修正 agent_prompt 單元測試 filter_by_label 匯入路徑（CI 測試編譯擋下 PR #117）
d9b8176d SA-217: 實作 agent-prompt 子命令 (REQ-217)

Changed files:
- crates/oh-my-moda-cli/src/commands/agent_prompt/tests.rs：把 use crate::filter::filter_by_label 改為 use oh_my_moda_cli::filter::filter_by_label。binary crate root 沒有 filter 模組，lib 模組須走完整 crate 路徑；測試模組編譯錯誤擋下 PR #117（CI 測試編譯失敗）。
- docs/notes/swe/SA-217.md：補寫本輪（2026-12-14 swe-20261323）筆記：結果、根因、教訓。

Acceptance Criteria (REQ-217):
- AC-217-01: ommd agent-prompt reviewer "..." 顯示 reviewer 代理回應（假設 reviewer 已載入）。
- AC-217-02: ommd agent-prompt nonexistent "test" 回錯誤訊息表明代理不存在。
- AC-217-03: 回應不加入 ommd memory 或主會話對話歷史（使用獨立的 throwaway Agent 執行）。
- AC-217-04: 支援代理名稱與標籤兩種指定方式。
- AC-217-05: cargo test --workspace 全綠（由 GitHub Actions 判定；本機不編譯）。

本機不編譯、不跑測試，由 GitHub Actions cargo test --workspace 判定。
