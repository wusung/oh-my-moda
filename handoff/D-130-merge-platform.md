**Task ID:** D-130
**PR:** #619 https://github.com/wusung/oh-my-moda/pull/619
**分支：** D-130-swe-20262226
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-130-swe-20262226
**Head：** f032888dbdc264ba9596a34c3f1e828f75c94d72
**標題：** D-130: tracing 紀錄改寫 stderr，stream-json 不再混入
**開立：** task_pr.py 2026-12-22 22:29:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-130
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-130-swe-20262226.md

## 根因
`crates/oh-my-moda-cli/src/app.rs` `async_main` 的兩個 `tracing_subscriber::fmt()` 沒有指定 writer，預設寫 stdout。`--verbose` 開到 TRACE 後，reqwest／hyper 的紀錄混入 `-p` 的輸出，JSONL 無法解析。

## 修改
- 兩處都加 `.with_writer(std::io::stderr)`，層級不變。未帶 `--verbose` 時的 INFO 以上紀錄（目前只有 remote control server 使用）也改到 stderr。
- 新增整合測試 `tests/d130_verbose_stdout.rs`（本機 stub、隔離 HOME、假金鑰）。
- 新增筆記 `docs/notes/swe/D-130.md`。
- 既有測試沒有從 stdout 讀取 tracing 紀錄，不需修改。

## 驗收證據
- 修正前：新測試 `0 passed; 3 failed`（stdout 第一行為 `TRACE ommd::app: Verbose mode enabled`）。
- 修正後：3 項全 ok，涵蓋 stream-json 每行可解析且行數與不帶 `--verbose` 相同、json 整體可解析、text 只有模型回覆；三項都驗 TRACE／DEBUG 出現在 stderr。
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：exit 101，157 個 test result，合計 2077 passed／2 failed。
- 2 項失敗為 `commands::plugin::install::tests::{install_command_exit_one_sets_command_failed, install_command_exit_zero_no_stderr_both_false}`。症狀與已登錄的 D-054（平行執行時間歇失敗）相符，本 PR 未動該模組；單獨重跑 `plugin::install` 為 16 passed／0 failed。未在 main 上另跑全套比對。
- `module_lint.py`：MODULE-LINT OK。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #619 b7fa937677408baf1c8987f9f9dca71ab8eefd8f（pr_merge.py）
