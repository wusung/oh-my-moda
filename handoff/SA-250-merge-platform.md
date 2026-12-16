**Task ID:** SA-250
**PR:** #225 https://github.com/wusung/oh-my-moda/pull/225
**分支：** SA-250-swe-20261520
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261520
**Head：** 885db43adbd54555092f32adcaa967b10c3da613
**標題：** Redo 子代理 system prompt 明確標示子代理身份
**開立：** task_pr.py 2026-12-16 23:25:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-250 Redo（驗收失敗退回修正，第 2 輪）

Task ID: SA-250
分支: SA-250-swe-20261520
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261520
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-250-swe-20261525.md

git log --oneline main..HEAD:
885db43a SA-250: 解決與 main 合併衝突，消除 args.rs 重複定義；補寫 swe-20261530 筆記
2f0bc1ad SA-250: 修正 CI lint：args.rs 802→800 行，消除 module_lint 新違規
a8724892 SA-250: Redo 子代理 system prompt 明確標示子代理身份

退回原因（SA-250-verify-fail.md）：CI FAIL 49813015338 job=lint（合入 main 前擋下，PR #225 未合併）；PR #225 與 main 衝突（head 2f0bc1ad），GitHub 無法合併。

本次修正（只修本任務問題）：
- 以 `git merge main`（不 rebase／force）解決分支與 main 的合併衝突；collision 的 args.rs 已以 Edit 工具解決。
- crates/oh-my-moda-cli/src/args.rs：merge main 重新引入 commands/args/agent_prompt.rs / forward_subagent.rs 與其 use import，移除 args.rs 中重複的 inline struct 定義（ForwardSubagentArgs、AgentPromptArgs），消除 E0255；行為不變。
- docs/notes/swe/SA-250.md：補寫 2026-12-16 swe-20261530 筆記（結果、根因、教訓）。

本機驗證：
- cargo check --workspace --tests：EXIT=0。
- cargo test --workspace --no-fail-fast：EXIT=101，唯 commands::import::tests::build_plan_codex_extracts_model_from_toml（import/tests.rs:87）失敗，為與本任務無關的 pre-existing import/TOML 路徑斷言（未動 import 程式碼），其餘全 crate 測試皆通過。

驗收條件：
- AC-239-02：PASS（ommd agent-prompt --json 輸出的 default/explorer/claude-code-guide/code-review/plan 五種代理類型 prompt 欄位皆含「子代理」）。
- AC-239-01 / AC-239-03：⏭（模型端點 127.0.0.1:4000 回 HTTP 402，非實作缺陷，保持跳過）。

不合併、不移除 worktree、不直接執行 gh；交由推進器開 review tab 審查，merge-guard/CI 通過後由 pr-merge.sh 合併。

**已合入：** PR #225 45da9cb13e02446c27d826c4ff545035ecc8ce46（pr_merge.py）
