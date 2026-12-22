**Task ID:** SA-138
**PR:** #594 https://github.com/wusung/oh-my-moda/pull/594
**分支：** SA-138-swe-20262190
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262190/oh-my-moda
**Head：** 70dbab3ce92232a2c6fd3d1811f2e9b12f951a4f
**標題：** SA-138: hook progress heartbeat for -p/SDK long-running hooks
**開立：** task_pr.py 2026-12-22 14:41:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-138: hook progress heartbeat for -p/SDK long-running hooks (REQ-129)

## Summary
Add a best-effort progress heartbeat emitted every 30s while a hook command
runs long in non-interactive (-p/SDK) sessions, so a host such as Claude
Desktop won't mark the turn as hung. The heartbeat stops when the hook child
process exits (success, failure, or timeout), never carries hook stdout/stderr
or any secret, and a heartbeat send failure never aborts the turn.

## Changes
- `crates/oh-my-moda-hooks/src/hook.rs`
  - `run_hook_command` takes a `heartbeat_enabled` flag and spawns a heartbeat
    task gated by an `Arc<AtomicBool>` stop signal, stopped on child exit.
  - `HOOK_TIMEOUT` raised 30s -> 120s so long hooks (e.g. `sleep 75`) can
    complete and emit multiple heartbeats instead of being terminated before
    the first interval.
  - `Hooks` gains `pub(crate) heartbeat_enabled`, set by `Hooks::new` from
    `OMMD_NONINTERACTIVE`.
  - `send_heartbeat` emits a single progress line via `debug::log_with("hooks",
    ...)`; best-effort, never includes hook stdout/stderr.
- `crates/oh-my-moda-hooks/src/hook.rs` callers
  - `run_pre_tool_use` / `run_stop` pass `self.heartbeat_enabled`.
  - `run_interrupt` passes `false`.
- `crates/oh-my-moda-hooks/src/hook/tests.rs`
  - `heartbeat_send_writes_progress_only`: heartbeat content excludes stdout.
  - `heartbeat_enabled_runs_short_command` / `heartbeat_disabled_runs_short_command`: short hooks complete.
  - `heartbeat_disabled_by_default`: interactive/default disables heartbeat.
  - Existing `pre_tool_use_timeout_is_non_blocking` updated to 120s timeout.

## Acceptance (REQ-129)
- AC-129-01 long hook emits multiple heartbeats; AC-129-02 short hook unaffected;
  AC-129-03 interactive mode unchanged; AC-129-04 heartbeat excludes stdout canary;
  AC-129-05 heartbeat stops after timeout; AC-129-06 heartbeat failure best-effort.

## Verification
- `cargo check --workspace --tests` passes.
- `cargo test -p oh-my-moda-hooks`: 26 passed, 0 failed.

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #594 5859b806880bddeceb20dd2f42b90112c7b405bf（pr_merge.py）
