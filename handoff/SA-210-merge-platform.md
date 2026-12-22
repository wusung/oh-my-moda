**Task ID:** SA-210
**PR:** #590 https://github.com/wusung/oh-my-moda/pull/590
**分支：** SA-210-swe-20262165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165
**Head：** 9be65f2eb8b654388730eab50f1250712790ecba
**標題：** SA-210: 恢復 statusline before_prompt 觸發，修復 sa096_statusline 四測試失敗
**開立：** task_pr.py 2026-12-22 13:02:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20262165
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165
Original handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262189.md
Retried fail record: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md（末段「重驗：PR #590 CI FAIL（run 50972621950）」）

## 本次修正

CI lint PR #590 run 50972621950 NEWFAIL 4 個 sa096_statusline pty 測試（ac076_01_02_shows_output_and_passes_session_json、ac076_03_refresh_interval_runs_every_second、ac076_04_slow_script_is_killed_and_ui_stays_responsive、ac076_05_control_sequences_are_filtered）：status line 指令完全未執行（dump 未寫入、sleep 未啟動、refresh 0 次）。

根因：swe-20262185 的 7e592d8a5 將 `repl_bottom_prompt` 內的 `statusline::before_prompt()` 換成只呼叫 `enter_prompt()`（註解稱避免打亂固定底部區佈局）。`before_prompt` 才以 `Msg::Trigger { immediate: true }` 觸發 worker 執行 statusLine 命令（worker.rs `fire_due` 需要 payload 觸發），不呼叫則指令永遠不跑。本輪在 `oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_command.rs` 的 `repl_bottom_prompt` 恢復 `before_prompt(&agent)` 呼叫，使分隔線上方輸出與命令執行恢復如 main 分支設計；render.rs 維持 ASCII `"> "` 提示符（REQ-207 2026-12-16 PM 釐清），REQ-207 文件不改，與本任務無關的檔未動。

## 本次提交

`git log --oneline main..HEAD`：
9be65f2eb SA-210: 恢復 repl_bottom_prompt 的 statusline before_prompt 觸發，修復 sa096_statusline 四測試失敗
67af953e2 SA-210: 併入 main 解決 PR #590 衝結，保持模組化 lint 與 REQ-207 提示符修正
7e592d8a5 SA-210: 修正 PR #590 CI lint 失敗（interactive_loop 拆底部 bar 輔助函式，239 行→229 行＜baseline 235；render.rs input_prompt 改為固定 ">"，符合 2026-12-16 REQ-207 FR-207-03/09/10 釐清）
541bb3e6c SA-210: 實作固定底部輸入區（render/interactive/goal_command），嚴格 AC-207-14 pty 驗收，sa210_pty.py 進 repo

改了哪些檔與原因：僅 `oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_command.rs`（恢復 before_prompt 呼叫）與 `docs/notes/swe/SA-210.md`（本輪筆記：結果／根因／教訓），同一個 commit。

## 驗收條件

- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：sa096_statusline 5/5 通過；d018_input_echo 4/4；其餘全綠。auth::tests::resolve_auth_source_*、auth_status、d089_thinking 為憑證／環境與 base 既有現象，與本 diff 無關（未改動 auth/thinking 任何程式碼）
- module_lint：MODULE-LINT OK（無新違規；interactive_loop 230 ＜ baseline 235）
- shellcheck tests/acceptance/SA-210.sh：僅 SC2034 警告，無 error（未動此檔）

PR 保持開著，重推後同一張 PR 更新、重新 review。本輪不合併、不移除 worktree、不直接執行 gh。
