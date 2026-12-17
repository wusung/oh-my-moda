**Task ID:** SA-053
**PR:** #296 https://github.com/wusung/oh-my-moda/pull/296
**分支：** SA-053-swe-20261660
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-053-swe-20261660
**Head：** 40e4d64e7e7af843432032dfa8573c973a8a46fa
**標題：** Redo SA-053: --teleport fail-closed session restore
**開立：** task_pr.py 2026-12-18 02:51:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-053 Redo: --teleport fail-closed session restore

## 摘要
修正 `--teleport` 旗標從 stub 變為完整實作，符合 REQ-053 驗收條件。

## 變更
- `crates/oh-my-moda-cli/src/app.rs`: `--teleport <session-id>` 用 `resolve_teleport_target()` fail-closed 解析（UUID 或精確名稱，不自行建立會話）；`--teleport` 裸用恢復最近會話；載入後由 `run_command` 進入互動迴圈；非互動式 stdin 且無 prompt 時直接結束。
- `crates/oh-my-moda-cli/src/session_helpers.rs`: 新增 `TeleportExit` 與 `resolve_teleport_target`，從 app.rs 遷移以符合 module lint（app.rs ≤800，async_main ≤585）。
- `crates/oh-my-moda-cli/src/interactive.rs`: `/teleport` 裸用返回原會話；`/teleport <target>` 切換會話；狀態保留在 Agent。
- `crates/oh-my-moda-agent/src/agent.rs`: 新增 `teleport_mode` / `teleport_origin` / `teleport_current` 欄位。
- `docs/notes/swe/SA-053.md`: Redo 2026-12-18 筆記。

## 驗證
- `cargo check --workspace --tests`: OK
- `cargo test --workspace --no-fail-fast`: 全部通過（d018_input_echo 為環境預失敗，與本更動無關）
- `module_lint`: MODULE-LINT OK

不合併，不碰 main。
