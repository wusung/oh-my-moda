**Task ID:** SA-049
**PR:** #295 https://github.com/wusung/oh-my-moda/pull/295
**分支：** SA-049-swe-20261658
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658
**Head：** 1839a51bdc4e7b445d2ae70f29f8f2d4c9e7d3b2
**標題：** 修正 --print stdin 重播 flush 與模組 lint 基準超標（重推 SA-049）
**開立：** task_pr.py 2026-12-18 03:35:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-049（Redo：驗收失敗退回）
分支：SA-049-swe-20261658
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-049-swe-20261658.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261658 log --oneline main..HEAD`：
1839a51bd SA-049: 合併 --print 路徑重複的 replay 分支，使 default.rs::run 回到模組 lint 基準以下
d32880531 SA-049: 補寫 swe-20261661 驗收筆記（--replay-user-messages stdin 重播 flush 與斷管靜默忽略修正已於 4d06be7f6 驗通 sa049_replay 3/3 測試）
4d06be7f6 SA-049: Redo 修正 --replay-user-messages 將 stdin 重播至 stdout 的輸出遺失與斷管錯誤

本次修正與原因：
- CI lint（module_lint）：`oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs::run` 從基準 287 行成長到 294 行（AGENTS.md「程式碼結構：模組化」：基準內項目變大 → MODULE-LINT FAIL），擋下 CI。修正：合併 `--print` 路徑內兩個條件不同、本體完全相同的 `args.replay_user_messages` 分支，移除因此沒用到的 `has_prompt_from_args`，行為不變（AC-049-01/02/03 不變）；`run` 回到 287 行（不超基準），flush 與斷管靜默忽略保留（AC-049-01/03 / NFR-049-02）。
- docs/notes/swe/SA-049.md 增加 `## 2026-12-18 swe-20261663` 筆記節（結果、根因、教訓）。

驗收條件：AC-049-01/02/03 以 crates/oh-my-moda-cli/tests/sa049_replay.rs 自動化覆蓋（3 測試皆通過）；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（sa201 為與本任務無關之既往 flaky，單獨執行通過）；module_lint MODULE-LINT OK；merge-guard GUARD PASS（crates/ +219 −0，SA-049 為非純文件任務，crates/ 有程式碼改動）。

退回根因與筆記：docs/notes/swe/SA-049.md `## 2026-12-18 swe-20261663` 節。

本輪僅合併重複分支與筆記，無程式碼行為變更。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #295 1d3b1caefa52f5dd97a2d20c6b6d2f806781761c（pr_merge.py）
