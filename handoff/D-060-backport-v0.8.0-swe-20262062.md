**Task ID:** D-060-backport-v0.8.0
**From:** rel-triage（常駐 triage wD:pF8，出版線臨時 tab 已停用）
**To:** swe-20262062
**Assignee:** swe-20262062
**Background:** 出版 v0.8.0-rc.16 失敗：D-060（PR #514，merge commit 904d240601a1518ab29e0932e8f3d8503bcf537d）cherry-pick 到 release/v0.8.0（ce675cd8a，基底 v0.8.0-rc.15）衝突，卡出版。backport 分支 D-060-backport-v0.8.0 已從 v0.8.0-rc.15 開立，工作樹就緒。
**Scope:** 只做讓 cherry-pick 恢復的最小衝突解決；不改 .github/、scripts/、不整檔格式化；不寫合併單、不合併 main。
**Artifact Location:** 工作樹 /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0（oh-my-moda/ 內）
**Acceptance Criteria:**
- git cherry-pick 904d240601a1518ab29e0932e8f3d8503bcf537d 成功（衝突全解決、commit 存在）
- 在 worktree 的 oh-my-moda/ 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過
- 回報 commit hash 給 triage，後續由 triage 執行 `backport-register.sh --seal D-060-backport-v0.8.0`
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/sa013_tool_allowlist.rs、sa039_forward_subagent_text.rs、sa060_ultrareview.rs、sa118_interrupt.rs、sa133_unchecked_action.rs、sa202.rs、sa221_auth_request_path.rs、session.rs 及 oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs（確認目前 worktree 內各檔狀態，HEAD 已刪除或與 904d240 衝突）
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && git cherry-pick 904d240601a1518ab29e0932e8f3d8503bcf537d`，貼真實輸出（預期衝突，見下文）
3. 逐檔解決衝突（從 cherry-pick 輸出與 `git status` 取得實際清單；已知候選：sa013_tool_allowlist.rs、sa039_forward_subagent_text.rs、sa060_ultrareview.rs、sa118_interrupt.rs、sa133_unchecked_action.rs 被 HEAD 刪除但 904d240 有修改；sa202.rs、session.rs、anthropic.rs 內容衝突；sa221_auth_request_path.rs 被 HEAD 刪除但 904d240 有修改）。每檔決定：保留 D-060 的修改（讓 d060_max_tokens 模型清單上限邏輯生效）或保持 HEAD 刪除狀態，以最小範圍讓 cherry-pick 通過。
4. Bash：`git add <衝突檔案…> && git cherry-pick --continue`，貼真實輸出；確認 `git log -1 --format=%h` 為 cherry-pick 後的新 commit。
5. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5` 與 `cargo test --workspace --no-fail-fast 2>&1 | tail -10`，貼真實輸出，確認 0 失敗。
6. 回覆 triage：commit hash + 測試結果；接著 triage 執行 `backport-register.sh --seal D-060-backport-v0.8.0`，release.sh 下一輪合併。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；Edit 前必先 Read；old_string 從 Read 輸出逐字複製；主 tree 不 commit、不碰 release/* 分支；只在該 worktree 操作。
