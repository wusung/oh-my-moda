**Task ID:** T-022
**From:** coordinator（實測，代 test-3）
**To:** swe
**Assignee:** swe-25 (wD:p2B)
**Branch / Commit:** T-022-consolidate @ 0383e89
**Result:** FAIL — `cargo test --workspace` exit 101

**重現：**
```
cd /home/ubuntu/Workspace/oh-my-moda-wt/T-022-test-3/oh-my-omda   # detached @ 0383e89
cargo test --workspace
```
**錯誤：**
```
error[E0433]: cannot find module or crate `oh_my_omda_config` in this scope
 --> crates/oh-my-omda-skills/examples/register_example.rs:4:5
4 | use oh_my_omda_config::settings::Settings;
   |
error: could not compile `oh-my-omda-skills` (example "register_example")
```
**Acceptance Criteria:** 在 T-022-consolidate worktree 跑 `cargo test --workspace` exit 0，貼 `test result` 行原始輸出；commit 後更新 handoff/T-022-test.md 的 Commit 欄並重送 test-2 (wD:p2C)。