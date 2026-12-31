**Task ID:** D-281
**PR:** #983 https://github.com/wusung/oh-my-moda/pull/983
**分支：** D-281-swe-20262625
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-281-swe-20262625
**Head：** 4ecfdc22672c2780e001b46715d76dc27e38817a
**標題：** 遠端控制不再能用 /context 讀取本機會話
**開立：** task_pr.py 2026-12-29 23:00:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-281
**分支:** D-281-swe-20262625
**worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-281-swe-20262625
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-281-swe-20262625.md

`git log --oneline main..HEAD`:
3f63a8547 D-281: 遠端不再能用 /context 讀取本機會話
4ecfdc226 D-281: 測試改以會話檔作為對照

改動：
- oh-my-moda/crates/oh-my-moda-cli/src/remote_control/slash.rs：從遠端允許清單移除 `/context`；遠端輸入 `/context` / `/context all` 時回拒絕訊息，不執行指令；本機 `/context` 不變。
- oh-my-moda/crates/oh-my-moda-cli/src/remote_control/slash/tests.rs：將 `/context`、"/context all" 加入遠端拒絕清單的對照輸入。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa047_remote_control_reply.rs：新增 `remote_context_does_not_read_local_sessions`，驗證遠端 `/context` 不讀取本機會話、不送給模型；對照以本機 `ommd context all` 讀取會話檔。
- docs/usage.md：說明 `/context` 因讀取主機會話紀錄而被遠端拒絕（D-281）。
- docs/notes/swe/D-281.md：D-281 swe 筆記（根因、做法、後續由 SA-395 定義遠端可見範圍）。

驗收條件：
- 遠端 `/context` / `/context all` 回 `Error: /context is not available over remote control; run it in a local ommd session.`，exit code 1，不送給模型。
- 本機 `/context` 不受影響。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #983 849d6156bf4eca85c6bacc152d57bdd5b80c4a19（pr_merge.py）
