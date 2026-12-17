**Task ID:** SA-049
**PR:** #295 https://github.com/wusung/oh-my-moda/pull/295
**分支：** SA-049-swe-20261658
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658
**Head：** 4d06be7f65f0336f2991084e68b365e5b555dee0
**標題：** Redo 修正 --replay-user-messages stdin 重播輸出遺失與斷管錯誤
**開立：** task_pr.py 2026-12-18 02:11:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-049（Redo：驗收失敗退回）
分支：SA-049-swe-20261658
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-049-swe-20261658.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658 log --oneline main..HEAD`：
4d06be7f6 SA-049: Redo 修正 --replay-user-messages 將 stdin 重播至 stdout 的輸出遺失與斷管錯誤

逐條退回原因對應修正（見 docs/acceptance/SA-049.md）：
- AC-049-01 ❌（驗收 #1）：`echo "test input" | ommd --replay-user-messages --print "processing"` 輸出僅 "processing"，遺失原始 "test input"。修正：crates/oh-my-moda-cli/src/commands/default.rs `--print` 路徑在 replay `print!` 後立即 `io::stdout().flush()`，並在 `process::exit(0/1)` 前 flush，避免管線全緩衝下緩衝區被 `process::exit` 捨棄；stdout 現在輸出重播的 stdin 與處理結果（FR-049-02）。
- AC-049-03 ❌（驗收 #3）：大量輸入出現 "broken pipe error"。修正：flush 靜默忽略 BrokenPipe，不中斷作業，亦不導致記憶體/緩衝區問題（NFR-049-02）。
- AC-049-02 ✅（驗收 #2）：未指定旗標時輸出不含原始 stdin，行為未變更，無需修改（FR-049-03）。

驗收條件：AC-049-01/02/03 均以新增測試 crates/oh-my-moda-cli/tests/sa049_replay.rs 自動化覆蓋（3 測試皆通過）；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（sa201 兩項為與本任務無關之既往 flaky，單獨執行通過）。
退回根因與筆記：docs/notes/swe/SA-049.md `## 2026-12-18 swe-20261658 Redo` 節。
