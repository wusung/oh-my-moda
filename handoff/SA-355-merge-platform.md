**Task ID:** SA-355
**PR:** #975 https://github.com/wusung/oh-my-moda/pull/975
**分支：** SA-355-swe-20262610
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262610
**Head：** 56ffec0bcd12fade5099d09013ded4af6a531173
**標題：** 核准選單可附加說明，並可在存檔前修改規則
**開立：** task_pr.py 2026-12-29 19:27:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
核准選單新增兩項功能（REQ-316 FR-316-12、21、22）：

- 游標在 Yes 或 No 時按 Tab，可以附加一段文字給模型。選 No 並附文字時，回合繼續。
- Bash 的「不再詢問」只有一條規則時，可以先修改規則再存檔；規則無效時不存檔也不執行，並顯示原因。

另修正選單文字剛好放得下時仍被截掉一個字的問題。

測試：cli sa355_ 59 項、sa381_ 28 項，agent loop_ 108 項、approval_prompt 42 項通過。`bottom_bar/menu/tests.rs` 的單元測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #975 e3420b7eff8ca39aa1bc4381a560ac7246524ec0（pr_merge.py）
