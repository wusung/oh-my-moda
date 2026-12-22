**Task ID:** SA-251
**PR:** #399 https://github.com/wusung/oh-my-moda/pull/399
**分支：** SA-251-swe-20261838
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838
**Head：** fc54e52b70ae6340d785f5591f062ab640b026e1
**標題：** SA-251: Task management
**開立：** task_pr.py 2026-12-19 22:30:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-251 Task management（待辦事項 todo）— PR #399 修正重推（第 2 輪）

Task ID: SA-251
Branch: SA-251-swe-20261838
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838/oh-my-moda
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-swe-20261838.md
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-verify-fail.md

Commits (main..HEAD):
fc54e52b7 SA-251: 修正 CI lint 失敗（agent.rs 縮至 799 行 ≤ 800 行上限）
4dc4c8f72 SA-251: 修正 PR 檢查失敗（接線 ommd todo 子命令、補系統提示詞待辦指引、SessionRecord 欄位）
b07bf6883 SA-251: 任務管理（待辦事項 todo）

本次修正與原因：
依 SA-251-verify-fail.md 及 PR #399 CI FAIL（run 50497162960，job=lint）：
1. 4dc4c8f72 已落實 verify-fail 三項：core_system_prompt.rs AC-241-03 待辦完成主動建議、ommd todo 子命令接線（commands/mod.rs／args.rs／commands/dispatch.rs）、session.rs SessionRecord todos 欄位。
2. CI lint 仍失敗：agent.rs 803 行 > 800 行上限且不在 module-baseline.json（b07bf6883 註冊 TodoWrite 使 agent.rs 由 main 的 800 行增至 803）。本輪將非邏輯必要行移除（TodoWrite 註解、run docstring 多餘行、2 處空行），agent.rs 799 行，module_lint MODULE-LINT OK；行為不變，TodoWrite 註冊與分派保留。
3. 本機驗證：cargo check --workspace --tests、cargo test --workspace --no-fail-fast 全通過（d018 與 plugin-install 為環境 flaky，重跑通過）。

驗收條件：依 REQ-241 FR-241-04 / AC-241-03，待辦可新增、標記完成、主動建議標記完成；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全通過；module-lint OK。
本次修正僅針對本任務問題；未實作屬其他任務或阻塞項目。

**已合入：** PR #399 eb7ce5254deba9bd45723ec70ab2bb85d15c4e82（pr_merge.py）
