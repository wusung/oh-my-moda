**Task ID:** SA-444
**PR:** #1217 https://github.com/wusung/oh-my-moda/pull/1217
**分支：** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**Head：** 8516392cf923761d42cdd7be1d4072a10d768626
**標題：** 子行程標記與提示行移除
**開立：** task_pr.py 2027-01-01 23:56:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-444
分支: SA-444-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
派工單: handoff/SA-444-lead.md（原派工 SA-444-swe-20262987.md；SA-444-swe-20262999.md 不存在，沿用本 worktree）

git log --oneline main..HEAD:
$(cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 && git log --oneline main..HEAD)

改動檔與原因:
- crates/oh-my-moda-config/src/plugin_hint.rs：修正 Filter 跨 chunk 判斷，每個以換行結束的完整行獨立判斷是否為 <claude-code-hint />，避免標誌行被切到兩段輸出片段時因「整段非標誌」而殘漏（cli sa444_hint_lines_are_removed_when_the_command_fails_or_times_out、sa444_hint_lines_are_removed_from_background_and_saved_output 失敗根因）。pump（Bash stdout/stderr）與 strip（hook 輸出）共用此 Filter。
- crates/oh-my-moda-config/src/plugin_hint/tests.rs：補 sa444_hint_split_across_chunks_is_removed 與 sa444_non_hint_partial_line_passes_immediately 單元測試。
- crates/oh-my-moda-cli/tests/it/sa444_subprocess_marker.rs：把逾時案例 sleep 30 改為 sleep 5（仍大於 OMMD_BASH_TIMEOUT_SECS=1，保留逾時驗證），修消慢機器上「ommd -p 沒有結束」的 STEP 逾時 panic；不放寬任何斷言。

驗收條件 (AC):
- AC-412-01：Bash 前景、背景、command hook 印出 CLAUDECODE=1 / CLAUDE_CODE_CHILD_SESSION=1。
- AC-412-02：stderr 整行提示移除、行中內嵌標籤保留；涵蓋命令失敗、逾時、背景輸出檔、超限存檔。
- AC-412-04：-p 合格提示移除、不詢問、不安裝；hook stdout 的提示行不進模型。

本機驗收（GitHub quick_test，全部 QUICK PASS）:
- oh-my-moda-cli sa444_：10 passed
- oh-my-moda-cli d116_：10 passed
- oh-my-moda-cli sa314_：17 passed

本機不跑 cargo test／build；合併判定以 PR CI 為準。

已知限制（寫進 docs/notes/swe/SA-444.md）: JSON 欄位（additionalContext、updatedToolOutput）與 http hook 回應內的提示不處理；行首有 BOM 或 ANSI 色碼的行保留；讀取 task 被中止時，暫存中的未完行不會寫出。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
