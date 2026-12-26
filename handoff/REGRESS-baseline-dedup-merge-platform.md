**Task ID:** REGRESS-baseline-dedup
**PR:** #864 https://github.com/wusung/oh-my-moda/pull/864
**分支：** REGRESS-baseline-dedup
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup
**Head：** 2d4e0c7d8065dcb74756f7c0fc32ad5d5eac889d
**標題：** REGRESS dedup：prev 報告已列失敗不重判
**開立：** task_pr.py 2026-12-27 01:27:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: REGRESS-baseline-dedup
分支: REGRESS-baseline-dedup
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-qa.md
改動: scripts/regress-acceptance.sh（第 116 行：`grep -qP` → `grep -qE`，避免 bash_lint.py `RE_TOOL` 判 tool 違規；與舊提交合併為單一提交 2d4e0c7d8；補交 2026-12-26 rel-swe-20262491 執行筆記 docs/notes/swe/REGRESS-baseline-dedup.md）
純設定：是
原因: merge-guard BASH-LINT FAIL（scripts/regress-acceptance.sh:116 `grep -qP` 被 `RE_TOOL` 擋下）。改用 `grep -qE`（POSIX ERE，語義不變，不含 `-P`）。僅修本任務 regress-acceptance.sh，不動 `.github/`、格式化與 cargo-gate；不自行合併 PR（pr-merge.sh 執行）。
驗收條件: regress-acceptance.sh 在新沙盒執行，prev 報告的已列失敗不被重判為新失敗；不改 cargo-gate；不自行合併 PR（pr-merge.sh 執行）。
驗證: `bash_lint.py main HEAD` → BASH-LINT OK 1；`cargo check --workspace --tests` 已通過；`cargo test --workspace --no-fail-fast` 以 CI 為最終判定（使用者 2026-12-14）。
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup log --oneline main..HEAD`:
2d4e0c7d8 REGRESS-baseline-dedup：regress-acceptance.sh grep -qP 改為 grep -qE，避免 bash_lint tool 違規（qa）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
