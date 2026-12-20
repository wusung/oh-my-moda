**Task ID:** SA-074
**PR:** #519 https://github.com/wusung/oh-my-moda/pull/519
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**Head：** cd946e05be16816a65bceb9a944fab506a5eea87
**標題：** Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次結束 rc 0
**開立：** task_pr.py 2026-12-20 17:19:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074（Redo）
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20262019.md
**REQ：** oh-my-moda/docs/requirements/sa/REQ-016-run.md（交接單引用的 REQ-016-debug 有誤，依驗收檔與 PM 判定採 REQ-016-run）

## main..HEAD
```
cd946e05b Merge branch 'main' into SA-074-swe-20262019
393a29823 SA-074: Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次正常結束 rc 0
```

## 逐條對應退回原因（docs/acceptance/SA-074.md，rc.11 重驗＋PM 2026-12-20 16:20 判定）
1. **AC-016-01**：「初始 prompt `test` 只以「> test」回顯在畫面上，未送給模型（stub 請求數 0）」
   - 根因：`interactive.rs` `read_stdin_units` 在 `args_run` 時只 `println!` 初始 prompt 並回傳空輸入。
   - 修正：移除該分支，初始 prompt 一律送出（與無 `--run` 的互動路徑相同）；移除不再使用的 `args_run` 參數。
2. **FR-016-03（PM 併入本 Redo）**：「`--run` 互動中送 Ctrl+C 兩次程序仍未退出」
   - 根因：提示列未接管 SIGINT，依繼承處置（預設 rc 130；繼承 SIG_IGN 則無反應）。
   - 修正：新增 `crates/oh-my-moda-cli/src/prompt_sigint.rs`，只在 TTY 提示列讀取期間接管 SIGINT：第一次印 `Press Ctrl-C again to exit`；第二次將 stdin 換成 /dev/null，讀取得 EOF，走正常結束路徑（Goodbye、還原 bracketed paste、atexit 清理），rc 0；第三次以上 `_exit(0)` 保險。提交任何一行即歸零。turn 期間仍由 turn_interrupt 接管（不變）。

## 未做（依 PM 裁決）
- REQ 的 `-r` 短旗標：`-r` 屬 `--resume`（對標 CC），`--run` 維持 long-only，PM 裁決不採。
- NFR-016-01／02：未列 AC，不在本輪範圍。

## 測試
- 新增 `crates/oh-my-moda-cli/tests/sa074_run_loop.rs`（pty＋計數 mock）：
  - `ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0`：mock 收到 1 個請求、畫面出現 `ECHO[sa074ping]`、輸入 exit 後 rc 0 → ok
  - `fr016_03_ctrl_c_twice_at_run_prompt_exits_rc0`：第一次 Ctrl+C 有提示、第二次 rc 0 → ok
- 單元測試 `prompt_sigint::tests` 2 項 ok
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：122 組 test result ok；唯一失敗為 `d057_print_permission_mode` 4 項（「no model configured」），main 既有紅燈，由 MAIN-CI-fail-b3edeebdc874（PR #513）處理，與本改動無關（`--print` 路徑未改）。
- module_lint：MODULE-LINT OK；interactive_loop 基準 238→237

## 驗收條件
- AC-016-01：`ommd --run --print "test"` 進互動、顯示提示符，初始 prompt 送模型並得回應，輸入 exit 後 rc 0。
- AC-016-02：無 `--run` 的 `--print` 路徑未改動。
- FR-016-03：`--run` 提示列 Ctrl+C 兩次 → rc 0。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
