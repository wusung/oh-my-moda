**Task ID:** DEVELOP-REGRESS-37237a7
**From:** coordinator（使用者指示直接修復 main）
**To:** platform（wD:pZ）
**分支:** DEVELOP-REGRESS-37237a7-mainfix
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-mainfix
**大量刪除：** 刪除含衝突標記、不會被編譯的殘留檔 crates/oh-my-moda-agent/src/loop_.rs.backup（2542 行）、crates/oh-my-moda-agent/src/loop_.rs（-95 行）、crates/oh-my-moda-agent/src/agent.rs（0 行）
**Background:** main（PR #5 合入後）無法編譯，且 3 個測試失敗：agent.rs 缺收尾括號；loop_.rs 非串流 tool loop 解衝突時重複了 no-progress／permission／plan／參數合併（process_tool_call 已做），造成 no-progress 計數兩倍、NeedsPrompt 問兩次。
**改動:**
- f3d507e（cherry-pick e4a8f99）agent.rs 補 3 行收尾括號
- f142ff5 loop_.rs 恢復 v0.1.4-rc.2 的非串流寫法（只呼叫 process_tool_call）；移除未使用的 import／函式；git rm loop_.rs.backup
**cargo check 最後 2 行:**
```
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s
```
**git log main..HEAD:**
```
f142ff5 D-005: restore non-streaming tool loop to v0.1.4-rc.2 (no-progress / ac200_07 regression)
f3d507e SA-011: Fix unclosed delimiter in agent.rs
```
**驗收條件:** cargo build --workspace 通過；cargo test --workspace --no-fail-fast 全部 0 failed，含 loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls、test_no_progress_limit_env_override、d023_interactive_tool_rendering::ac200_07_user_mode_keeps_y_n_prompt（scratch 實測：555 passed／0 failed）。
