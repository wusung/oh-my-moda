**Task ID:** CC-ALLTOOLS
**PR:** #166 https://github.com/wusung/oh-my-moda/pull/166
**分支：** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**Head：** 2c838e2a68c1344a7d4f0ee96604cbebfa7d0e86
**標題：** CC-ALLTOOLS qa 驗收腳本 (REQ-250)
**開立：** task_pr.py 2026-12-15 12:08:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** CC-ALLTOOLS
**分支:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh/oh-my-moda
**Head:** 2c838e2a

改了哪些檔與原因：
- 新增 tests/acceptance/CC-ALLTOOLS.sh：REQ-250 AC-250-R04 行為驗收（--tools '' 拒絕 exit 2；--tools "bogus" 應 exit 2 並列有效工具名）。
- 純文件任務，僅新增 qa 腳本，不改實作。

驗收條件（REQ-250 §6 AC-250-R04）：
- --tools "" → exit 2，訊息含 "requires at least one tool name"（PASS，已實測）。
- --tools "bogus" → exit 2 且 stderr 列有效工具名（FAIL，ommd 僅印 "no prompt given"，不列有效名稱）。
- QA-ACCEPTANCE FAIL（R04-2 未達標），與 docs/acceptance/CC-ALLTOOLS.md #2 ❌ 一致。

**純文件：** 是

git log --oneline main..HEAD:
2c838e2a qa: add CC-ALLTOOLS acceptance script (REQ-250)
