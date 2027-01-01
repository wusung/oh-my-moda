**Task ID:** D-420
**PR:** #1179 https://github.com/wusung/oh-my-moda/pull/1179
**分支：** D-420-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-420-swe-20262796
**Head：** 1e80ff775182133636e5a99b1102147895d09922
**標題：** SessionStart hook 的過長內容存成檔案
**開立：** task_pr.py 2027-01-01 03:53:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-420
**分支:** D-420-swe-20262796

SessionStart hook 回傳的內容過長時，完整內容存入會話目錄，模型收到摘要與檔案路徑。以前這個時間點還沒有會話目錄可用，超過上限的部分直接遺失。

`/clear` 與恢復會話之後，存到新會話的目錄。

Commit `1e80ff775`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1735 項通過（run 53024814854）
- oh-my-moda-cli `d420_`：3 項通過（run 53027942961）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1179 c70702761513b353b827c1b3ed8bfdce7a174a9a（pr_merge.py）
