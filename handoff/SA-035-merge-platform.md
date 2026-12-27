**Task ID:** SA-035
**PR:** #882 https://github.com/wusung/oh-my-moda/pull/882
**分支：** SA-035-swe-20262504
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504
**Head：** cf31eabee8c48ba0cf5bfe0c72e994f21ddaedac
**標題：** SA-035: 實作 --agent / --agents 占位處理
**開立：** task_pr.py 2026-12-27 10:37:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-035
分支: SA-035-swe-20262504
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504/oh-my-moda
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-swe-20262519.md

git log --oneline main..HEAD:
cf31eabee SA-035: 補 2026-12-27 swe-20262519 修正筆記（CI/merge-guard 退回原因與教訓）
bfdc14774 SA-035: 補充 swe-20262519 修正筆記（重推 PR #882）
31296a7ed SA-035: --agent / --agents 占位輸出改寫 stderr，避免污染 --print / --list-models stdout
7d5d0099a SA-035: 交接單回覆區更新（commit b5397ed47、PR #882）
b5397ed47 SA-035: 交接單回覆區（commit 3cb896b71、PR #882、測試結果）
3cb896b71 SA-035: 實作 --agent / --agents 占位處理

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/setup/agent_types.rs：把 "Agent type: <type>" 從 stdout (println!) 改為 stderr (eprintln!)，避免 --print / --list-models 等無子命令執行的 stdout 被啟動通知污染（CI boot1b_model 與 d105_classifier_retry 列印模式測試失敗的根因）。程式碼修正已在 31296a7ed 完成。
- crates/oh-my-moda-cli/tests/sa035_agent.rs：相應將斷言從 stdout 改為 stderr。
- handoff/SA-035-agent.md：已移除（任務 PR 不得改 handoff/，merge-guard 退回原因）。
- docs/notes/swe/SA-035.md：本次補充 2026-12-27 swe-20262519 修正筆記（結果／根因／教訓）。

驗收條件（對齊 SA-035-merge-platform.md）：
- `ommd --agent demo --agents '{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}' --print "test"` 顯示 "Agent type: demo"（stderr），不因解析錯誤退出。
- 提供錯誤 JSON 時，程式回報 "Error loading agent definitions: ..."（stderr）並以非零退出。
- 未提供 --agent 或 --agents 時，程式顯示 "Agent type: default"（stderr）。

本機驗證：
- cargo check --workspace --tests：通過（exit 0）
- cargo test -p oh-my-moda-cli --test boot1b_model：7/7 通過（含 list_models_prints_endpoint_models）
- cargo test -p oh-my-moda-cli --test d105_classifier_retry：9/9 通過（含 ac11/ac13/ac14/ac15/ac16 列印模式）
- cargo test -p oh-my-moda-cli --test sa035_agent：3/3 通過
- d089_thinking::always_thinking_setting_enables_default_budget_and_env_zero_disables 失敗為預先存在缺陷（thinking budget 數字不符，與 --agent/--agents 占位無關），不在退回檔失敗項目內，依步驟 8 不在此 PR 修；CI 仍為最終判定。

純程式碼任務，非純文件；crates/ 無淨刪 >150 行情事。
