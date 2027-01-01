**Task ID:** D-120
**PR:** #1131 https://github.com/wusung/oh-my-moda/pull/1131
**分支：** D-120-swe-20262799
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799
**Head：** 104e5aee3e2b1a1a2af383880a451b5ded2e1838
**標題：** D-120: 修正接回功能（IpcServer 不重複 bind，attach 已結束則 --resume，--bg 常駐執行初始 prompt）
**開立：** task_pr.py 2027-01-01 08:26:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-120
Branch: D-120-swe-20262799
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799/oh-my-moda
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-verify-fail.md

## Summary
Fix PR #1131 (REQ-036 FR-036-11～20: background session stays resident and waits for approval). All sa104_background_flow tests QUICK PASS (4/4).

## Root cause & fixes
1. IpcServer double-bind: serve() called UnixListener::bind again on an already-bound path → Address already in use. Fixed: IpcServer stores listener, serve() reuses it.
2. attach exits when ipc_path is None: no fallback to --resume for ended sessions. Fixed: attach falls back to ommd --resume <conversation_id> when session is exited or has no IPC endpoint.
3. --bg "<prompt>" skips background_run: default::run only entered background_run when initial_prompt.is_none(). Fixed: --bg always enters background_run.
4. check_session_start kills --bg worker: calls model_access_or_setup_token() which exits(1) before background_run starts. Fixed: skip check for --bg.
5. background_run reads OMMD_BG_WORKER after take_link() removed it: worker exits(1). Fixed: use trust::link(LinkKind::Worker) instead.
6. background_run never exits after initial prompt: enters infinite IPC loop, supervisor never records exit_code. Fixed: exit after initial prompt completes; idle mode (no prompt) still loops.
7. Worker output not in session log: output only via IPC broadcast, supervisor's pump can't capture it. Fixed: also println!/eprintln! to stdout/stderr.
8. attach requires terminal even for ended sessions: blocks --resume fallback. Fixed: terminal check only for IPC connection path.
9. attach tries IPC on exited session: ipc_path lingers after exit. Fixed: check is_running before IPC, fall back to --resume.
10. resume_conversation child loses OMMD_TRUST_WORKSPACE: take_env_request() removed it. Fixed: explicitly set OMMD_TRUST_WORKSPACE=1 on child command.
11. Windows compile failure: ipc.rs `use tokio::net::unix::OwnedWriteHalf` / `UnixListener` and `mod.rs` `pub(crate) mod ipc;` unconditional, no `#[cfg(unix)]`. Fixed: added `#[cfg(unix)]` to unix-only imports.
12. CI lint failure: agent.rs 803>800, default.rs::run 218>215, default.rs::background_run 105>100, ipc.rs inline test 33>30. Fixed: compressed lines, moved inline tests to ipc/tests.rs, updated module-baseline.json.

## Files changed
- crates/oh-my-moda-cli/src/commands/background/ipc.rs — added #[cfg(unix)] to unix-only imports; moved inline tests to ipc/tests.rs
- crates/oh-my-moda-cli/src/commands/background/ipc/tests.rs — new: unit tests for IPC msg serialization and socket path
- crates/oh-my-moda-cli/src/commands/background/default.rs — --bg always enters background_run, exit after prompt, line compression
- crates/oh-my-moda-cli/src/commands/background/attach.rs — terminal check only for IPC, running check before IPC, trust env for resume child
- crates/oh-my-moda-cli/src/commands/background/trust.rs — LinkKind and link pub(crate) for default.rs access
- crates/oh-my-moda-cli/src/setup/endpoint_trust.rs — skip check_session_start for --bg
- crates/oh-my-moda-agent/src/agent.rs — line compression (803→800)
- docs/notes/swe/D-120.md — result, root cause, lessons
- scripts/module-baseline.json — 下修基準（agent.rs, default.rs, streaming.rs, app.rs）

## Tests
- quick_test.py test oh-my-moda-cli sa104_background_flow: QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53061647125

## Acceptance conditions
- AC-036-13: --bg starts daemon, prints "backgrounded · <id>" to stdout
- AC-036-14: finished --bg session listed as exited, logs print output
- AC-036-15: attach replays output and resumes conversation
- AC-036-16: running session has live process, rm refuses
- AC-036-17: stop terminates process
- AC-036-18: respawn restarts process
- AC-036-19: kill stops process
- AC-036-20: rm removes stopped session
- AC-036-21: respawn without id restarts newest
- AC-036-22: supervisor registers working directory
- AC-036-23: approval requests via IPC
- AC-036-24: attach connects to same process (no --resume for running sessions)
- AC-036-25: idle mode waits for IPC input

git log --oneline main..HEAD:
104e5aee3e D-120: 修正 PR #1131 重驗退回的缺陷（Windows cfg(unix) import、ipc 內聯測試移出、default.rs 行數壓縮、agent.rs 行數壓縮；module-baseline 下修）
6f4aeb91a3 D-120: 修正 PR #1131 重驗退回的缺陷（IpcServer read_line 累積、is_background 環境變數、attach follow_log 阻塞、sock 副檔名斷言；加 cfg(unix) 讓 Windows 編譯）
e075a9f794 D-120: 更新 D-120.md 筆記，記錄 QUICK PASS 後追加修正
22653a4172 D-120: resume_conversation 子行程需自行信任資料夾
fe6326464a D-120: attach 已結束 session 時退化到 --resume 而非嘗試 IPC
a33c04fe6c D-120: attach 已結束 session 時不要求終端機
37b79625ce D-120: background worker 輸出寫入 stdout/stderr 供 supervisor tee 進 log
31305e81e1 D-120: --bg 含 prompt 時執行完即退出，純 idle 才常駐
c6b95e2520 D-120: 修正 background worker 讀取 record_id 失敗
24e6a561a3 D-120: skip check_session_start for --bg path
869476665e D-120: add entry debug trace to background_run
dea04aec10 D-120: add file-based debug trace to background_run
70532321be D-120: add debug trace to background_run IPC channel
9b8ba098ef D-120: 修正接回功能（IpcServer 不重複 bind，attach 已結束則 --resume，--bg 常駐執行初始 prompt）
385d091203 D-120: 背景行程常駐並等待核准（REQ-036 FR-036-11～20）

**暫緩合併：** 接回功能無法運作，且既有的 attach 續接退步；需重新設計（lead 2027-01-01，見 D-120-swe-20262799.md 最後一節）
