## 2026-12-19 swe-20261805

結果：verify-fail.md 稱 `set_percent_writes_settings` 預置鍵為 `autocompact`，但本 worktree（HEAD b23b501f7）的 `crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 讀寫皆為 `autoCompactWindow`；`git diff b23b501f7^1 b23b501f7` 對該檔無異動。`cargo test -p oh-my-moda-cli set_percent_writes_settings`：1 passed，無需代碼修正。

根因：鍵名不一致並不存在於此樹（可能已在更早修正中解決，或 verify-fail 描述的是 PR #370 分支合併前的狀態）；CI NEWFAIL 在此快照中無法重現。

教訓：修改前先以 `git show`/`grep` 確認工作樹實際內容，不只依回傳文件敘述；以 `cargo test` 實測決定是否需要修正（AGENTS.md：報告不可盡信）。
