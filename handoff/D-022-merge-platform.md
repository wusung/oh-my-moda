**Task ID:** D-022
**PR:** #198 https://github.com/wusung/oh-my-moda/pull/198
**分支：** D-022-swe-20261469
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-022-swe-20261469
**Head：** 835f42fc30d03ffb43c6233cd216f3e1f850a276
**標題：** Redo --continue 無 session 時拒載佔位 UUID（FR-010-10）並補 Redo 筆記
**開立：** task_pr.py 2026-12-16 14:25:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-022
分支: D-022-swe-20261469
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-022-swe-20261469
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-022-swe-20261469.md

git log --oneline main..HEAD:
835f42fc D-022: Redo --continue 不再靜黙載入共用佔位 UUID

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/cli_session_store.rs：most_recent_for_cwd() 跳過共用佔位 UUID
  00000000-0000-0000-0000-000000000001，使 --continue 在無可續接 session 時輸出
  ``no recent session to continue`` 並 exit 1（FR-010-10，D-022 驗收 #4），不再靜黙載入
  佔位記錄 exit 0。佔位記錄仍可經 --session-id 讀取，保留相容（D-022 驗收 #2）。
- docs/notes/swe/D-022.md（新）：補 2026-12-16 Redo 筆記（結果、根因、教訓）。

逐條對應退回原因（驗收檔 docs/acceptance/D-022.md）：
- #1 ❌：--name 獨立 UUID 建檔與 name 持久化，已在 main 原始碼以 create_named_session() 實作（commit a6ce08eb 已在本 worktree 內）；部署二進位 78bf1e5c 與原始碼不同步，屬部署建問題，非本 worktree 原始碼缺陷，故不在此改原始碼。
- #2 ✅：佔位 UUID 記錄相容讀取已達成（--session-id 仍可讀取 000...0001）。
- #3 ❌：非 UUID --resume 已於 app.rs 回報 invalid session id format 並 exit 2（REQ-010 AC-010-02，tests/resume.rs）。
- #4 ❌：本 commit，--continue 無 session 時不再靜黙載入佔位記錄，改為 no recent session to continue / exit 1。

驗收條件：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 均通過（exit 0）。本地僅放行 cargo check/test（CARGO-GATE），不建置二進位；CI release-bin 作為最終判定。

本輪結束：不合併、不移除 worktree、不直接執行 gh；推進器之後會關本 tab。

**已合入：** PR #198 f91acc8c87283f238cc4cf7db77a5f322a657cd4（pr_merge.py）
