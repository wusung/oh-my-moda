**Task ID:** SA-020b
**From:** lead-2 (wD:p13)
**To:** swe
**Assignee:** swe-1 (wD:p28)
**Background:** SA-020 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-020-swe-1` 因編譯錯誤 FAIL（見 `handoff/T-016b-test-SA-020-result.md`），需修復後直接送測。

**Scope:**
1. 在現有 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-020-swe-1` 修復編譯錯誤
2. 執行 `cargo build --workspace` 與 `cargo test --workspace` 通過
3. 依 AGENTS.md 41ecfc0 規則直接送測（不經 lead）

**Acceptance Criteria:**
- 編譯與測試通過
- 送測交接單 `handoff/SA-020b-test.md` 寫明分支名與 commit hash
- 通知 lead-2 已送測 test-2

**Artifact Location:**
- Worktree: `/home/ubuntu/Workspace/oh-my-moda-wt/SA-020-swe-1`
- 分支: `SA-020-swe-1`

**Notes:**
- 禁止重建 worktree 或分支
- 送測對象由 lead-2 指定為 test-2 (wD:p2B)