**Task ID:** D-318
**PR:** #988 https://github.com/wusung/oh-my-moda/pull/988
**分支：** D-318-swe-20262631
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-318-swe-20262631
**Head：** 4d770474b555fb8e3e01660ed884640958e9f620
**標題：** /skill load 與 /skill remove 在會話中保留
**開立：** task_pr.py 2026-12-30 00:07:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式的 `/skill load` 顯示載入成功，之後的 `/skill list` 卻是空的。原因是斜線命令在暫存 agent 上執行，只寫回輸出風格，沒有寫回已載入的技能。

- 命令執行後，已載入技能的清單有變動就寫回主會話；命令失敗時也寫回。
- 清單沒有變動時不寫回，避免蓋掉執行期間其他地方的改動。

測試（GitHub Actions）：cli `d318_` 1、`d320_` 6、`d159_` 2；agent `d102_` 7，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #988 d14dcbc9293586b78d730cc912ec4aea28b57ce6（pr_merge.py）
