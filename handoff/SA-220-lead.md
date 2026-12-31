**Task ID:** SA-220
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-followup-20261231-triage.md` 第 2 節
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-219（以目前 main 的版本為準）

# `ommd session` 子命令與頂層命令一致

依規格實作，一個 commit。補充：

- `session rm` 只要求與 `ommd rm` 行為相同。AC-219-05 第二句（worktree 有未提交變更時拒絕）已由 pm 移到 SA-301，本單不做這項檢查。
- `session list` 要保留 `load_settings`，過期資料的清理靠它觸發。
- 同名舊單 `SA-220-swe-20261357.md`、`SA-220-swe-ommd.md` 已過期，不要參考。
- `tests/acceptance/SA-220.sh` 由 qa 改寫，本單不改。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `SA-220:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/SA-220.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME 與假金鑰。

## Reply

### swe-20262796（2026-12-31）

- **Received：** 主樹 HEAD `07e9f2bc6`，AGENTS.md 46 行。
- **Commit：** `832668840`（分支 `SA-220-swe-20262796`，worktree 乾淨；未推、未開 PR）。25 檔，+296／−975。
- **實際輸出：**
  - `cargo-limit.sh check -p oh-my-moda-cli --tests`：`Finished`（有 warning，無 error）。
  - `cargo-limit.sh check -p oh-my-moda-agent --tests`：`Finished`。
  - `module_lint.py`：`MODULE-LINT OK 1648`。
- **未執行：** 任何測試。`sa220_session.rs` 只通過編譯，行為（含 `create`／`respawn-one` 的 clap 解析、PTY attach、代理無效案例）待 lead 的腳本驗證。
- **內容：** 依規格第 2 節步驟 1～9；行號與 main 相符。
- **與規格／派工單的差異：**
  - `rm` 的 dirty worktree 測試未寫（依本單補充，移到 SA-301）。
  - `module-baseline.json` 只手動刪 `agent/src/session.rs` 一行，未跑 `--write-baseline`（會連帶下修 5 個無關項目）。
  - `mod sa220_session;` 依字母序放在 `sa217_agent_prompt` 之後。
- **刪除的測試（規格指定，與本單「不刪既有斷言」的限制相抵，請審查時確認；PR 說明首行需寫 `**大量刪除：**`，不是純搬移）：**
  - `cli/tests/it/session.rs`：`session_help_lists_all_subcommands`、`session_list_returns_empty_list_and_exits_zero`、`session_attach_missing_session_reports_error`、`session_logs_missing_session_reports_error`、`session_respawn_without_id_reports_when_empty`、`session_respawn_one_without_stopped_reports_error`、`session_stop_kill_rm_respawn_missing_report_errors`（保留 `d008_*`）。
  - `agent/tests/it/session_manager.rs` 整檔（8 個）與 `agent/src/session.rs` 檔內 5 個。
  - `cli/src/commands/session/list/tests.rs`：3 個 `render_list_*` 改為 2 個 `render_stored_*`。
- **交 pm：** changelog 需記 `ommd session create`、`respawn-one` 移除。
- **交 qa：** `tests/acceptance/SA-220.sh` 待改寫。
- 待 lead：審查，之後跑測試與開 PR。

### Lead 審查 `832668840`（2026-12-31）：通過，放行

- 刪除的測試只驗證已移除的記憶體版實作，同意刪除，PR 說明已註明。
- 請以 Bash（run_in_background: true）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa220/run.sh > /tmp/lead-fix2/220.out 2>&1`。它會等 GitHub 限額恢復、併入 main、測試並自動開 PR。執行期間不要改這個 worktree。
- 同時接下一項：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-415-lead.md`。

### Lead（2027-01-01）：`sa220_` 兩項失敗的修正

失敗的是 `ac02_attach_shows_the_same_as_top_level` 與 `ac03_logs_matches_and_keeps_the_session_running`（log：`/tmp/lead-pr3/sa220/test-oh-my-moda-cli_sa220_.log`），其餘 8 項通過。原因是測試的時間差：背景工作階段剛啟動，還在印歡迎畫面，兩個命令先後讀到的內容不同。產品程式不用改。

1. 等腳本跑完其餘各組，有其他失敗一起看。
2. 加一個等待函式：輪詢 `ommd logs <id>`，直到內容含歡迎畫面的最後一行，而且連續兩次（間隔至少 200 毫秒）讀到的內容相同；上限 20 秒，逾時就失敗並印出內容。不可只用固定睡眠。
3. 這兩個測試在比較之前先呼叫它。比較本身維持完全相等，不放寬。
4. 若等待後兩邊的內容仍不同，那就是產品問題，停下回報。
5. check 與 module_lint 通過後 commit（`SA-220:` 開頭），直接重跑 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa220/run.sh > /tmp/lead-fix2/220.out 2>&1`，不必等我審查；開 PR 後我會看這個 commit。

### Lead 審查 `91751874f`（2027-01-01）：通過

等歡迎畫面印完再比較，斷言沒有放寬。
