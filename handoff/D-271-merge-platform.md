**Task ID:** D-271
**PR:** #985 https://github.com/wusung/oh-my-moda/pull/985
**分支：** D-271-swe-20262630
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-271-swe-20262630
**Head：** dc31ba6d3de29e614e6dc544c9ccd51374d1d400
**標題：** grep 的 --include= 等選項接受未加引號的萬用字元
**開立：** task_pr.py 2026-12-29 23:51:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-271

- 唯讀指令判定：`grep` 的 `--include=`、`--exclude=`、`--exclude-dir=` 的值可以含未加引號的萬用字元，例如 `grep -r --include=*.rs foo src`，不再要求確認。
- 只放寬這三個選項；路徑與 Read 規則照常檢查，其他指令與選項不變。

測試（GitHub Actions）：config 單元測試 `readonly` 102、config `d172_`、cli `d172_` 22，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #985 c49355cf13123cd2063c83aef83c26b2c4084f26（pr_merge.py）
