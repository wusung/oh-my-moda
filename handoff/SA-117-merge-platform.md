**Task ID:** SA-117
**PR:** #282 https://github.com/wusung/oh-my-moda/pull/282
**分支：** SA-117-swe-20261625
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261625
**Head：** df35d0ececd63f921973540c66155af88a670769
**標題：** SA-117: implement accept-program CLI subcommand (REQ-108)
**開立：** task_pr.py 2026-12-17 21:16:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-117: accept-program CLI subcommand (REQ-108)

### Summary
Implement `ommd accept-program [path]` (REQ-108 / FR-108-01～04, AC-108-01～03).

- `accept-program [path]`: records the program (SHA-256 hash, size, canonical path, accepted-at) into the local allow-list at `~/.moda/accepted-programs.json` (overridable via `OMMD_ACCEPT_PROGRAM_DATA_FILE`).
- `accept-program` (no path): lists recently changed programs sorted by accepted time descending.
- `accept-program --help`: clap-derived usage description.
- Nonexistent path: clear error message + non-zero exit (NFR-108-02).
- Runtime state is not changed (NFR-108-01); read-only on local files, no network.

### Files
- `crates/oh-my-moda-cli/src/commands/accept_program.rs` — new command implementation
- `crates/oh-my-moda-cli/src/commands/accept_program/tests.rs` — unit tests
- `crates/oh-my-moda-cli/src/commands/mod.rs` — module registration
- `crates/oh-my-moda-cli/src/args.rs` — `AcceptProgram` variant in `Commands` enum
- `crates/oh-my-moda-cli/src/app.rs` — dispatch branch

### Verification
- `cargo check --workspace --tests` → OK
- `cargo test --workspace --no-fail-fast` → OK (incl. 3 accept_program unit tests)
- `python3 -I scripts/py/module_lint.py` → MODULE-LINT OK, exit 0

Commit: df35d0ec (SA-117)

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #282 d0949ff95c765c6c34df46c1c86193474a4219e0（pr_merge.py）
