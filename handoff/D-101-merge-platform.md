**Task ID:** D-101
**PR:** #589 https://github.com/wusung/oh-my-moda/pull/589
**分支：** D-101-swe-20262181
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-101-swe-20262181
**Head：** d3ceda14ce7f7155266992bebad9a42deb2a11d9
**標題：** fix CI lint: shrink default.rs::run back into module baseline
**開立：** task_pr.py 2026-12-22 11:34:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-101 CI lint 修正（重推 PR #589，同一張 PR 更新）

Task ID: D-101
Branch: D-101-swe-20262181
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-101-swe-20262181
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/D-101-swe-20262184.md
Fail record: /home/ubuntu/Workspace/oh-my-moda/handoff/D-101-verify-fail.md (CI FAIL 50957091601, job=lint)

## Change and reason

module_lint ratchet: commands/default.rs::run is listed in module-baseline.json at 258 lines. D-101 wrote the --plugin-dir/--plugin-url loading block directly into run(), growing it to 286 lines. A baseline-internal item growing is a module_lint FAIL, which blocked PR #589 before merge.

This fix extracts the plugin loading into load_print_plugins() (<= 100 lines), shrinking run to 255 lines (<= 258 baseline). module-baseline.json is downgraded run 258 -> 255 via --write-baseline in the same commit. The --plugin-dir/--plugin-url behavior itself is unchanged.

d3ceda14c D-101: 將 -p 外掛載入區塊抽出為 load_print_plugins，使 default.rs::run 縮回 module baseline 內（修 CI lint FAIL）
1613419f4 D-101: load --plugin-dir/--plugin-url in -p (print) path

## Acceptance

- cargo check --workspace --tests: no error, no new warning
- cargo test --workspace --no-fail-fast: d101_print_plugins 5/5 pass; only the 3 pre-existing env-credential failures on main remain (auth, auth_status, d089_thinking), out of scope for this task
- module_lint: MODULE-LINT OK

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #589 482fcf8c2fe9c2bdc3db449fe1f220aa997e230f（pr_merge.py）
