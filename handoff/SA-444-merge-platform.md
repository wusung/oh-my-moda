**Task ID:** SA-444
**PR:** #1224 https://github.com/wusung/oh-my-moda/pull/1224
**分支：** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**Head：** b1336944d4fe0dd832b3317276e5206aa521bec7
**標題：** 子行程標記與提示行移除
**開立：** task_pr.py 2027-01-02 03:10:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-444
分支: SA-444-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
派工單: handoff/SA-444-lead.md（原派工 SA-444-swe-20262987.md）

本次修正與原因:
- merge-guard FAIL：task PR 不得改 handoff/。以 `git checkout main -- <指定檔>` 逐檔還原非本任務的 handoff/ 異動與 DEPLOYMENTS.md，確認 `git diff main -- handoff/` 為空；不帶入非本任務交接單。
- PR #1217 與 main 衝結：分支以 main 為父親重新建立（reset --soft），僅保留 SA-444 本任務負載，不夾帶非本任務改動。
- crates/ 淨刪 6280 行與 D-391/D-405 行為退化：已移除，此次 main..HEAD 僅保留 SA-444 子行程標記（mark_agent_child，CLAUDECODE／CLAUDE_CODE_CHILD_SESSION）與提示行移除（plugin_hint::strip），不夾帶非本任務改動。
- plugin_hint::is_hint 未檢查 64KiB LIMIT（sa444_long_lines_pass_through 失敗）：超過暫存上限的長行視為一般文字，已在 is_hint 加 `line.len() <= LIMIT` 門檻。
- merge-guard BASH-LINT FAIL（新增 docs/architecture/SANDBOX-RENAME/proto/*.sh new-file）：分支以 main 為父親重新建立，不包含舊提交的 proto/*.sh new-file，bash_lint main..HEAD 為 BASH-LINT OK。

git log --oneline main..HEAD:
b1336944d SA-444: 子行程標記與提示行移除

驗收條件 (AC):
- AC-412-01：Bash 前景、背景、command hook 印出 CLAUDECODE=1 / CLAUDE_CODE_CHILD_SESSION=1。
- AC-412-02：stderr 整行提示移除、行中內嵌標籤保留；涵蓋命令失敗、逾時、背景輸出檔、超限存檔。
- AC-412-04：-p 合格提示移除、不詢問、不安裝；hook stdout 的提示行不進模型。

本機驗收（GitHub quick_test，全部 QUICK PASS）:
- oh-my-moda-cli sa444_：10 passed（run 53185165269）
- oh-my-moda-config --lib sa444_：6 passed（run 53185436173）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
