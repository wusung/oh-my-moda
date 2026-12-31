**Task ID:** SA-304
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**狀態：** 可派；純搬移，小單

# SA-304 批 0：`/model` 分派移到 `interactive/local_commands.rs`

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-304/design.md` 第 4.1 節，照該節實作。

1. 行為不變，不夾帶其他改動。`interactive.rs` 與 `interactive_loop` 的行數不可增加。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit；基準檔若可下修就一起下修。訊息以 `SA-304:` 開頭。
3. 不改任何既有測試；證據是 CI 測試清單與 main 相同。
4. 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
5. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 更正（2027-01-01）

等 SA-384 與 SA-396 都合入 main 後才派，三者都改 `interactive.rs`。

## Reply

### lead 稽核（2027-01-01）

未派。等 PR #1158（SA-384）與 #1144（SA-396）合入。
