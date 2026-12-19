**Task ID:** SA-251
**PR:** #399 https://github.com/wusung/oh-my-moda/pull/399
**分支：** SA-251-swe-20261838
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838
**Head：** 4dc4c8f7254ad3fc5de1629a2087e5d78b2ea40d
**標題：** SA-251: Task management
**開立：** task_pr.py 2026-12-19 22:10:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-251 Task management（待辦事項 todo）— PR #399 修正重推

Task ID: SA-251
Branch: SA-251-swe-20261838
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838/oh-my-moda
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-swe-20261838.md
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-verify-fail.md

Commits (main..HEAD):
4dc4c8f72 SA-251: 修正 PR 檢查失敗（接線 ommd todo 子命令、補系統提示詞待辦指引、SessionRecord 欄位）
b07bf6883 SA-251: 任務管理（待辦事項 todo）

Files changed:
- oh-my-moda/crates/oh-my-moda-agent/src/core_system_prompt.rs
- oh-my-moda/crates/oh-my-moda-agent/src/todo/tests.rs
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs
- oh-my-moda/crates/oh-my-moda-cli/src/commands/dispatch.rs
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mod.rs
- oh-my-moda/crates/oh-my-moda-cli/src/commands/todo/tests.rs
- oh-my-moda/crates/oh-my-moda-cli/src/session.rs
- docs/notes/swe/SA-251.md

Why: PR #399 review agent FAIL（merge-guard/CI/review 擋下，未合併 main）。依 SA-251-verify-fail.md 補落實的三項：
1. AC-241-03：core_system_prompt.rs 加入主動建議將待辦標記為完成的指引（先前合併單宣稱已改，實際 diff 不含此檔）。
2. ommd todo 子命令接線：commands/mod.rs、args.rs、commands/dispatch.rs 三檔先前皆未變更，commands/todo.rs 為死碼；今補齊模組登記、clap 子命令與分派。
3. CLI session.rs SessionRecord 建構處補 todos 欄位，與 agent 端 SessionRecord 欄位對齊，避免 CLI 端重新序列化時靜默丟棄待辦（cargo check --workspace 編譯失敗項）。

Acceptance Criteria: 依 REQ-241 FR-241-04 / AC-241-03，待辦可新增、標記完成、主動建議標記完成。

驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全通過；module-lint OK。
本次修正僅針對本任務問題；未實作屬其他任務或阻塞項目。
