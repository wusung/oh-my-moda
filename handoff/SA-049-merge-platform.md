**Task ID:** SA-049
**PR:** #295 https://github.com/wusung/oh-my-moda/pull/295
**分支：** SA-049-swe-20261658
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658
**Head：** d32880531841be88eabcf721ff99a176a09bc00c
**標題：** Redo 修正 --replay-user-messages stdin 重播輸出遺失與斷管錯誤（重推）
**開立：** task_pr.py 2026-12-18 03:04:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-049（Redo：驗收失敗退回）
分支：SA-049-swe-20261658
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-049-swe-20261658.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658 log --oneline main..HEAD`：
d32880531 SA-049: 補寫 swe-20261661 驗收筆記（--replay-user-messages stdin 重播 flush 與斷管靜默忽略修正已於 4d06be7f6 驗通 sa049_replay 3/3 測試）
4d06be7f6 SA-049: Redo 修正 --replay-user-messages 將 stdin 重播至 stdout 的輸出遺失與斷管錯誤

逐條退回原因對應修正（見 docs/acceptance/SA-049.md）：
- AC-049-01 ❌→✅：`echo "test input" | ommd --replay-user-messages --print "processing"` 輸出僅 "processing"，遺失原始 "test input" → `--print` 路徑在 replay `print!` 後立即 `io::stdout().flush()`，並在 `process::exit(0/1)` 前 flush，避免管線全緩衝下緩衝區被 `process::exit` 捨棄；stdout 現在輸出重播的 stdin 與處理結果（FR-049-02）。
- AC-049-03 ❌→✅：大量輸入出現 "broken pipe error" → flush 用 `let _ = io::stdout().flush()` 靜默忽略 BrokenPipe，不中斷作業（NFR-049-02）。
- AC-049-02 ✅：未指定旗標時輸出不含原始 stdin，行為未變更（FR-049-03）。

驗收條件：AC-049-01/02/03 均以新增測試 crates/oh-my-moda-cli/tests/sa049_replay.rs 自動化覆蓋（3 測試皆通過）；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（sa201 兩項為與本任務無關之既往 flaky，單獨執行通過；d018 同樣單獨執行通過）。
退回根因與筆記：docs/notes/swe/SA-049.md `## 2026-12-18 swe-20261661` 節。

本次修正與原因：replay 寫入後立即 flush 並靜默忽略斷管，修正 stdout 全緩衝導致的重播內容遺失與大量輸入斷管錯誤；新增 sa049_replay.rs 三測試自動化覆蓋 AC-049-01/02/03。本輪僅補驗收筆記，無程式碼行為變更。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
