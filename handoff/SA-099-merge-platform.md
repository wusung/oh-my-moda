**Task ID:** SA-099
**PR:** #382 https://github.com/wusung/oh-my-moda/pull/382
**分支：** SA-099-swe-20261815
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261815
**Head：** 5a2bde4a3e290848470bcd9f596c02660c3e1441
**標題：** /context 視窗使用量視覺化（REQ-080）
**開立：** task_pr.py 2026-12-19 15:10:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-099-swe-20261815
分支：SA-099-swe-20261815
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261815
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-swe-20261815.md
Commits（main..HEAD）：
5a2bde4a3 SA-099: 實作 /context 視窗使用量視覺化（REQ-080）

改動（僅本任務問題）：
- oh-my-moda/crates/oh-my-moda-agent/src/context_command.rs：/context 視窗使用量視覺化的單一實作來源（REQ-080）。支援 `all` 參數（`/context all` 展開逐項明細）；60 欄（含）以下終端降級為列表（AC-080-05）；顯示視窗大小、已用／剩餘 token、各類百分比網格、≥80% 警告、>100% 超出量與 `/compact` 釋放建議、Top 耗用項目與最佳化建議。本地 token 計算，不發 API 請求（NFR-080-01）。
- oh-my-moda/crates/oh-my-moda-agent/src/context_command/tests.rs（新）：12 個單元測試，對應 AC-080-01～05（百分比與已用/上限一致、top 項目排序與建議、超限超出量＋/compact、all 條目較多且帶 token 數、60 欄降級列表、端到端讀取最近會話）。
- oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs：`/context all` 參數下放至 handle_context_command。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/context.rs：改為委派 agent 實作的薄分派層（入口只做分派與輸出）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/context/tests.rs（刪）：隨重複實作一併移除，測試已遷移至 agent 端 tests.rs。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/dispatch.rs：`run()` 改為 async 並 await。

驗收條件：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：全通過（0 失敗）
- module_lint：MODULE-LINT OK 303
- git merge-tree main HEAD：乾淨，無衝突
- AC-080-01～05 均有對應測試並通過

**大量刪除：** 將 CLI `commands/context.rs` 與 agent `context_command.rs` 的重複實作合併為 agent crate 單一來源，淨刪 crates/ 約 311 行；測試遷移至 `context_command/tests.rs`，CI 測試清單與 main 相同且皆通過。

**已合入：** PR #382 dcd33a1fc613f6d2a479a9c792e987bb40582bf3（pr_merge.py）
