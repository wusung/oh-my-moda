**Task ID:** D-101
**PR:** #589 https://github.com/wusung/oh-my-moda/pull/589
**分支：** D-101-swe-20262181
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-101-swe-20262181
**Head：** 1613419f4798156f9c756e211ad18924dfd85b33
**標題：** D-101: load --plugin-dir/--plugin-url in -p (print) path
**開立：** task_pr.py 2026-12-22 10:46:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-101: Honor `--plugin-dir`/`--plugin-url` in `-p`/`--print` (incl. stream-json) for Claude Code parity.

## Changes
- `crates/oh-my-moda-cli/src/commands/default.rs`: In the `-p` path, load the validated `--plugin-dir` and downloaded `--plugin-url` into `print_agent` before `load_installed_plugins` (D-092 registry), so explicitly-specified plugins take precedence and name collisions skip the registry load. Safe mode keeps skipping.
- `crates/oh-my-moda-cli/tests/d101_print_plugins.rs` (new): integration tests for `-p --plugin-dir`, `-p --plugin-url`, safe-mode skips, and stream-json.
- `crates/oh-my-moda-cli/Cargo.toml`: add `zip` dev-dependency for the zip-based `--plugin-url` test.

## Acceptance
- `-p --plugin-dir <dir>` plugin skill available (stderr load message)
- `-p --plugin-url <url>` plugin skill available
- safe mode ignores `--plugin-dir`/`--plugin-url` (exit behavior unchanged)
- `cargo check --workspace --tests`: no error, no new warning
- `cargo test --workspace --no-fail-fast`: all D-101 tests pass (5/5).
  Note: 3 pre-existing failures unrelated to D-101 (oh-my-moda-agent auth, auth_status, d089_thinking) stem from OMMD_AUTH_TOKEN/OMMD_API_KEY env resolution and exist on main.

Depends: D-092 (PR #529, merged).

Co-Authored-By: Claude Code <noreply@anthropic.com>
