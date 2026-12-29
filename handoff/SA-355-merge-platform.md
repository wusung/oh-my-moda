**Task ID:** SA-355
**PR:** #953 https://github.com/wusung/oh-my-moda/pull/953
**分支：** SA-355-swe-20262580
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580
**Head：** c5cd92e7dfa795e7c0c91069281789da1d3596f7
**標題：** SA-355: 核准選單的「不再詢問」與切換 accept edits（B2a）
**開立：** task_pr.py 2026-12-29 10:01:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-355（B2a，PR 檢查修正 第 3 輪）
**分支：** SA-355-swe-20262580
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262591.md（退回檔：handoff/SA-355-verify-fail.md）

## 本次修正
1. 與 main 衝突（main `5ac6e90c7`，含 SA-353 合入）：`oh-my-moda-cli/tests/it/main.rs` 保留 `mod sa353_sandbox_git;`、`mod sa353_sandbox_worktree;`、`mod sa355_accept_edits;` 三行（依字母序）。合併 commit `c5cd92e7d`。
2. d280、d174：已在 `88e853686` 修正（lead 已審），本輪未改程式碼。

## 未做的退回項目
無。退回檔所列三項（衝突、d280、d174）皆已處理。

## 驗證（GitHub，本 head c5cd92e7d）
- module_lint：`MODULE-LINT OK 1229`（本機）
- `oh-my-moda-cli sa355_`：22 passed — 52429495627

## 提交
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 log --oneline main..HEAD`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #953 46a5b40b4a5316470e3bb0e99e5e73b7d1d85c65（pr_merge.py）
