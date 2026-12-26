**Task ID:** MAIN-CI-fail-e1156f622b60
**失敗項目：** CI FAIL（run 51988601857，commit e1156f622b60），d226_sandbox_links::repeated_swaps_never_reach_another_session
**失敗測試：** crates/oh-my-moda-cli/tests/d226_sandbox_links.rs:203 repeated_swaps_never_reach_another_session

**原因（ci-result.sh + git log 分析）：**
> JOB build-test failure
> FAILED d226_sandbox_links::repeated_swaps_never_reach_another_session
> CI FAIL 51988601857 tests=1 d226_sandbox_links::repeated_swaps_never_reach_another_session

上次綠 049564a6a08e → 失敗 e1156f622b60 之間無直接改動 d226 相關程式碼的 commit。PR #838（d54fc0a4bb，D-226 背景迴圈競態修正）已在失敗 commit ancestry 中（merge-base --is-ancestor → YES），但同一測試仍在 run 51988601857 失敗，且先前於 run 51801453421 / commit fcde94c9b 已失敗過（第 2 次以上出現）。依新政策，不得以偶發結案，需查根因。殘餘失敗可能指向其他競態路徑（restore.rs abandon / registry 收尾時序）。

**建議修正點：** 調查 `crates/oh-my-moda-cli/tests/d226_sandbox_links.rs` 與相關的登記／清理時序（registry、restore、abandon），找出 PR #838 未涵蓋的競態路徑並修正。本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit，CI 仍為最終判定。只修本任務的問題。

**分類：** 實作缺陷
