**Task ID:** MAIN-CI-fail-12a727893512
**失敗項目：** CI FAIL（run 51998517693，commit 12a727893512），d235_worktree_state::l11_parallel_sessions_do_not_interfere
**失敗測試：** crates/oh-my-moda-cli/tests/d235_worktree_state.rs:443 l11_parallel_sessions_do_not_interfere

**原因（ci-result.sh + git log 分析）：**
> JOB build-test failure
> FAILED d235_worktree_state::l11_parallel_sessions_do_not_interfere
> CI FAIL 51998517693 tests=1 d235_worktree_state::l11_parallel_sessions_do_not_interfere

上次綠 14de914c0903 → 失敗 12a727893512 之間的 commit 包含 D-301（`0ecdada10`，`active_registry.rs` 並行 `register_in`／`remove_created_dirs` 重試）。l11 測試兩平行會話共用同一 Repos 與登記目錄，D-301 重試可能不足以涵蓋所有競態路徑（兩 ommd 行程並行建立／刪除登記目錄）。非偶發，產品缺陷。

**建議修正點：** 調查 `crates/oh-my-moda-cli/src/active_registry.rs` `register_in` 與 `remove_created_dirs` 在兩平行行程共用同一登記根目錄時的競態；必要時擴大重試範圍或改用更穩健的建目錄／寫入同步。本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit，CI 仍為最終判定。只修本任務的問題。

**分類：** 實作缺陷
