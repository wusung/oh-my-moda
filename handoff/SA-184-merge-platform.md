**Task ID:** SA-184
**PR:** #856 https://github.com/wusung/oh-my-moda/pull/856
**分支：** SA-184-swe-20262447
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-20262447
**Head：** eb6d52b5cc0c45da9b2e277bf8673558716c533b
**標題：** Redo 修正 usage.md 使用者可見文件的 ANTHROPIC_* 舊名
**開立：** task_pr.py 2026-12-26 19:11:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-184
**分支:** SA-184-swe-20262447
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-20262447
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-184-swe-20262447.md
**main..HEAD:**
eb6d52b5c SA-184: Redo 修正 usage.md MCP 範例與憑證清單改名
9fee2b628 SA-184: Redo 修正 docs/notes/swe/SA-184.md Redo 筆記

## 改動與原因
- docs/usage.md：MCP 設定範例 `"env": { "ANTHROPIC_API_KEY": "${ANTHROPIC_API_KEY}" }` 改為 OMMD_API_KEY；遠端伺服器拿不到憑證的變數清單，將 ANTHROPIC_API_KEY/ANTHROPIC_BASE_URL 改為 OMMD_*（舊名同樣列入）。這些是使用者可見文件，AC-184-07 僅允許舊名出現在棄用說明段落，故改名。
- docs/notes/swe/SA-184.md：新增 2026-12-26 swe-20262447 Redo 筆記（結果、根因、教訓）。

## 驗收條件
- AC-184-07：`rg -n 'ANTHROPIC_' docs/ README.md` 僅命中棄用說明段落。已修正 usage.md 內的非棄用段落命中。
- cargo check --workspace --tests：通過。
- cargo test --workspace --no-fail-fast：其餘套件 4650 通過、0 失敗。d114_git_matrix outer_repo_settings、submodule_settings 兩項為既有失敗（PTY 內 git pager 逾時），與本文件改動無關，供 lead 另立單修正。CI 仍為最終判定。

**純文件：** 是

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #856 0c88133123081586657167682e99603a1321bbbd（pr_merge.py）
