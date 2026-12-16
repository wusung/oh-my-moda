**Task ID:** SA-089
**PR:** #218 https://github.com/wusung/oh-my-moda/pull/218
**分支：** SA-089-swe-20261509
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261509
**Head：** 670c374cde38a62b7f5793224c4e90dc00bce289
**標題：** SA-089 Purge command
**開立：** task_pr.py 2026-12-16 20:29:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

實作 `ommd purge [path]` 子命令（REQ-069），刪除專案本地 Claude Code 資料（transcripts、tasks、file-history）與 ~/.claude.json 項目。

## 變更
- 新增 `crates/oh-my-moda-cli/src/commands/purge.rs`：核心實作，含 `--all/--dry-run/-i/--interactive/-y/--yes` 與 `~/.claude.json` .purge.bak 備份（NFR-069-02）。
- 註冊於 `commands/mod.rs`、`args.rs` (`Commands::Purge`)、`app.rs` 分發。
- 新增 `crates/oh-my-moda-cli/tests/purge.rs`：AC-069-01~05 整合測試 5 組。
- 新增 `docs/notes/swe/SA-089.md` 交辦筆記。

## 驗證
- `cargo check --workspace` 清編。
- `cargo test --workspace --no-fail-fast` 全部 388 測試通過（含 purge 5 組）。
- `module_lint.py` purge.rs 無違規。
