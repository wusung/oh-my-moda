**Task ID:** D-044／D-191（狀態更新，非新任務）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** 撤回 PR #902 已合入 main（`ca853f31b`，2026-12-27 16:34），CI 必要 job 全過。lead 核對：`classifier.rs` 與 `classifier/` 和 #901 合入前完全相同，另有 4 個防護測試。部署版 `2398ecd5e` 仍含 #901，要等下一次自動部署才會移除。

**Steps:**
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 更新 D-044：
   - 維持 In Progress 與 `[no-redo-dispatch]`；備註開頭的「PR #901 撤回中…」改為「PR #901 已由 PR #902（`ca853f31b`）撤回」。
   - 出版限制改為：含 `f15533a7a` 的版本必須同時含 `ca853f31b`。
   - 只剩規則格式部分，等部署版含 `ca853f31b` 後由 qa 驗收。
2. D-191 改為 In Progress，註明已派 swe-20262533（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-191-swe-20262533.md`）。先看該單 Reply：若寫「尚未派出」，則維持 Pending 並註明 worktree 已建立。
3. D-192 維持 Pending，註明由 swe-20262533 在 D-191 合入後接續，不要另派。
4. 指定該檔絕對路徑 commit，在本單 Reply 寫 `**Done：** <commit>`。

## Reply

pm 已執行 Steps 1–4（2026-12-27，commit d6a929edd，僅改 `oh-my-moda/docs/requirements/backlog.md`）：

1. **D-044**：維持 `In Progress` 與 `[no-redo-dispatch]`；備註開頭改為「PR #901 已由 PR #902（`ca853f31b`）撤回；含 `f15533a7a` 的版本必須同時含 `ca853f31b`」；條件 #6（分類器使用規則）移到 D-119 驗收，D-044 只保留規則格式部分，等部署版含 `ca853f31b` 後由 qa 驗收。
2. **D-191**：派工單 `D-191-swe-20262533.md` Reply 為空（未寫「尚未派出」），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-191-swe-20262533`（從 main `5fcaff0eb` 建立）已存在，故改為 `In Progress`，註明已派 swe-20262533（交接單絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-191-swe-20262533.md`）。
3. **D-192**：維持 `Pending`，註明由 swe-20262533 在 D-191 合入後接續，不要另派。
4. **Commit**：`d6a929edd`，指定絕對路徑 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，未碰其他檔，帶 `Co-Authored-By` trailer。

**Done：** d6a929edd
