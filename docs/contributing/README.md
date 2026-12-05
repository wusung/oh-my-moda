# 貢獻指南

本專案採內部協作流程，不接受外部提交。若要參與開發，請依以下流程進行：

1. 從 `develop` 分支建立專屬工作樹與分支（分支命名：`<TaskID>-<label>`）：
   ```bash
   git worktree add -b <TaskID>-<label> <worktree-path> develop
   ```
2. 在該工作樹內完成實作、測試與自審，commit 訊息須包含任務 ID。
3. rebase 到 `develop`，通過建置後，以 `git merge --ff-only` 合入 develop。
4. 批次整合由 `scripts/integrate.sh` 統一執行：取 develop 快照建置與測試，通過後合回 main 並部署。

詳細的角色分工、交接格式與整合規範見 [多角色開發流程](../workflow/README.md) 與 [AGENTS.md](../../AGENTS.md)。

請確保您的程式碼通過 `cargo build --workspace` 與 `cargo test --workspace`，並附上測試與自審報告。
