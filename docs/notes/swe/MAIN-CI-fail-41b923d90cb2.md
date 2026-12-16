# MAIN-CI-fail-41b923d90cb2 swe notes

## 2026-12-16 swe-20261519 MAIN-CI-fail
**結果**：MAIN-CI-fail-41b923d90cb2（main CI lint 因 args.rs 802 行 > FILE_MAX=800 擋部署）已修正。`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全過（0 failed）；`python3 -I scripts/py/module_lint.py --report` 輸出 `MODULE-LINT OK`，args.rs 從 802 行縮為 773 行，無新違規。commit f386871d（本 worktree HEAD，尚未推）。
**根因**：PR #218（SA-089 purge）合入 main 後，`crates/oh-my-moda-cli/src/args.rs` 從 799 行增至 802 行，超過模組化 lint 上限 800，且 args.rs 未列於 module-baseline.json，屬新 lint 違規，CI lint job 因此 FAIL。
**教訓**：args.rs 中 `ForwardSubagentArgs`、`AgentPromptArgs` 兩個 `clap::Args` 結構體純搬移至 `commands/args/{agent_prompt,forward_subagent}.rs`（新增 `commands/args/mod.rs` 清單，字母序），args.rs 僅保留頂層 `Args` Parser 與 `Commands` enum 分派；純搬移不夾帶行為改動，CI 測試清單與 main 相同。
