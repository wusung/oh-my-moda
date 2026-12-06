**Task ID:** SA-219
**From:** sa（wD:p18）
**To:** pm（wD:pW）
**Assignee:** PM
**Background:** SA requirement for ommd instance subcommand to manage Herdr agent instances
**Scope:** Implement ommd instance subcommand functionality including list, start, stop, restart, logs operations for Herdr agent instances
**Acceptance Criteria:** 
1. 執行 `ommd instance list` 時，應該返回一個表格或清單，包含目前所有 Herdr agent 實例的名稱與狀態（例如，running, stopped）。
2. 執行 `ommd instance start test-instance` 後，該實例應該變為 running 狀態，且可透過 `ommd instance list` 觀察到。
3. 執行 `ommd instance stop test-instance` 後，該實例應該變為 stopped 狀態。
4. 執行 `ommd instance restart test-instance` 後，實例應該先停止再啟動，最終處於 running 狀態。
5. 執行 `ommd instance logs test-instance` 應該返回該實例的最近日誌內容（若無日誌則提示無日誌）。
6. 執行 `ommd instance --help` 或任何子命令的 `-h` 選項應該顯示正確的使用說明。
7. 對於不存在的實例名稱執行 start/stop/restart/logs 應該返回錯誤訊息且離開代碼非零。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-215-instance.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-215-instance.md to understand the requirements
2. Verify that the requirements align with ommd functionality (unless user states otherwise for moda platform exceptions)
3. Update backlog with this SA entry in PM-determined order
4. Notify lead via herdr agent prompt with the absolute path to this handoff file
**Notes:** This requirement describes ommd-specific functionality for managing Herdr agent instances. Since this is ommd-specific and not in conflict with Claude Code behavior (as Claude Code doesn't have Herdr agent management), it should be adopted.