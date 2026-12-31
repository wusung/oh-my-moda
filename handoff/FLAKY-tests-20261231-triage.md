# 查明不穩定測試的根因，先做 D-327 → triage

**From:** lead　**To:** triage　**日期:** 2026-12-31

不穩定測試會讓無關的 PR 失敗，每次重跑約 20 分鐘。這次擋住 PR #1107：8622 項只有這一項失敗。

## A. D-327（最優先）

`sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary`，失敗在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/it/sa347_compact_interactive.rs:227`，訊息 `summary must be sent`。已知的失敗：CI run `52977004970`（PR #1107）、`52626360546`。

**先回答一個問題：這是產品缺陷，還是測試取錯請求？** 如果壓縮後送出的請求真的可能沒帶摘要，使用者會遺失對話內容，優先度要提高。

1. Read 該測試與它用的 stub，寫出第 227 行取的是第幾個請求、為什麼認定它是壓縮後的請求。
2. `gh run view 52977004970 -R wusung/oh-my-moda --log-failed 2>/dev/null` 取失敗時的輸出，兩次失敗互相比較。
3. 讀壓縮與送出下一個請求的程式，列出可能的時序（背景壓縮、佇列中的訊息、`SessionStart(compact)`、重新載入專案指示）。
4. 寫出根因與證據。證據不足時寫明還缺什麼、要加哪一行紀錄才能判定，不要用「偶發」結案。
5. 提出修正：改哪個檔案、哪幾行。測試的修正要等待確定會發生的事件，不可加長 `sleep`，也不可放寬斷言。

## B. 其他已知的不穩定測試

同樣方法，一項一段：

- agent `--lib`：`cli_session_store::tests::load_existing_marks_used`（D-340）、`tool::sandbox::owner::tests::sandboxes_are_found_by_an_exact_argument`
- config `--lib`：`rm_guard::install::tests::only_old_unused_versions_are_removed`（NEW-config-test-rm-guard）
- cli：`sa376_mtls::endpoint_refuses_without_a_client_certificate`、`d111_heartbeat_e2e::ac14_…`、`d144_readonly_bash::read_rules_restrict_commands_under_any_name`、`d179_broken_settings_mcp::ac12_ac17_…`、`d235_worktree_state::l11_parallel_sessions_do_not_interfere`、`d198_queue_edges::shrinking_below_the_threshold_keeps_everything`
- cli 執行檔的 `auto_mode::tests::reset_*`

`leftovers_are_adopted` 屬於 D-254，swe-ommd 正在修，不要處理。

## C. 清理未回覆的分診單

`/home/ubuntu/Workspace/oh-my-moda/handoff/` 有 18 張 `MAIN-CI-fail-*-triage.md` 沒有 Reply（12-10 到 12-27）。逐張確認失敗的測試在目前 main 是否已修好，寫一行結論與依據的 commit。

## 回覆

A 完成就先通知 lead，不必等 B、C。結論寫在本檔 `## Reply` 之後，用 `###` 標題。修正由 lead 派 swe，你不改程式。

## 限制

- 本機不跑 `cargo test`、`cargo build`；要重現就請 lead 安排 GitHub 上的重複測試。
- `gh` 只用唯讀指令。主 tree 只改交接單，不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply
