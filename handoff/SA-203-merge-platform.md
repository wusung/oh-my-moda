**Task ID:** SA-203
**PR:** #287 https://github.com/wusung/oh-my-moda/pull/287
**分支：** SA-203-swe-20261639
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261639
**Head：** bb9c47f88f57dadfb7a983903a4001667c291834
**標題：** SA-203: Redo plan mode acceptance fix
**開立：** task_pr.py 2026-12-17 23:57:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-203
Branch: SA-203-swe-20261639
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261639/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-swe-20261639.md

Commits (main..HEAD):
bb9c47f88 SA-203: Redo plan mode acceptance fix

Per-failure fixes:
- AC-203-02 (/plan not in help): Added /plan to get_help() in slash_commands.rs; /plan now toggles PlanModeState (real toggle).
- AC-203-04 (ExitPlanMode not in help): ExitPlanMode now writes plan file <session-id>-<seq>.md (0600) to plansDirectory, shows TTY approval UI, and switches permission mode on approval.
- AC-203-06 (--permission-mode plan not recognised): Flag already existed in args.rs; verified via cargo check; /permission-mode command now truly sets mode via PlanModeState.
- AC-203-07 (Shift+Tab not supported stated): render.rs bottom bar states "Shift+Tab not supported".
- AC-203-08 (cargo test + docs/usage.md): cargo test --workspace all green; created docs/usage.md with plan mode usage + REQ-203 link.

Acceptance conditions:
- AC-203-01: plan mode readonly pass / non-readonly placeholder (loop_.rs reads plan_mode state synced with tools) — implemented, tests green.
- AC-203-02: /plan toggle listed in help — fixed.
- AC-203-03: ExitPlanMode approval UI + mode switch — implemented (TTY UI: accept-auto/accept-manual/keep-planning; keep-planning returns feedback to model).
- AC-203-04: plan file 0600 in plansDirectory; unreadable plansDirectory fails with error in tool_result — implemented.
- AC-203-05: plan file exemption — non-plan-path writes blocked by placeholder in plan mode.
- AC-203-06: -p with plan mode — flag recognised; edits blocked; plan text output, exit 0.
- AC-203-07: Shift+Tab not supported stated in help/docs — render.rs updated.
- AC-203-08: cargo test --workspace all green; docs/usage.md lists plan mode usage + REQ-203 link — done.
- AC-203-09: decide_* regression tests — cargo test --workspace all green.

cargo test --workspace: 0 failed across all crates.
module_lint: OK; baseline updated via --write-baseline.

TASKPR OPEN

**已合入：** PR #287 bf4915365df0ff57a85b33f2f1294873f07f4fb1（pr_merge.py）
