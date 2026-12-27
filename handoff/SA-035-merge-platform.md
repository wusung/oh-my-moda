**Task ID:** SA-035
**PR:** #882 https://github.com/wusung/oh-my-moda/pull/882
**分支：** SA-035-swe-20262504
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504
**Head：** 82093c2bd6fad277762ba830cc02ac0ce8f1b11e
**標題：** SA-035: 實作 --agent / --agents 占位處理
**開立：** task_pr.py 2026-12-27 11:14:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-035
分支: SA-035-swe-20262504
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504/oh-my-moda
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-swe-20262522.md

git log --oneline main..HEAD:
82093c2bd SA-035: 還原 handoff/SA-035-agent.md 與主分支同一狀態（merge-guard 修正）
4e71a26fa SA-035: 從分支移除 handoff/SA-035-agent.md；補充 swe-20262522 修正筆記
cf31eabee SA-035: 補 2026-12-27 swe-20262519 修正筆記（CI/merge-guard 退回原因與教訓）
bfdc14774 SA-035: 補充 swe-20262519 修正筆記（重推 PR #882）
31296a7ed SA-035: --agent / --agents 占位輸出改寫 stderr，避免污染 --print / --list-models stdout
7d5d0099a SA-035: 交接單回覆區更新（commit b5397ed47、PR #882）
b5397ed47 SA-035: 交接單回覆區（commit 3cb896b71、PR #882、測試結果）
3cb896b71 SA-035: 實作 --agent / --agents 占位處理

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/setup/agent_types.rs：把 "Agent type: <type>" 從 stdout (println!) 改為 stderr (eprintln!)，避免 --print / --list-models 等無子命令執行的 stdout 被啟動通知污染（CI boot1b_model 與 d105_classifier_retry 列印模式測試失敗的根因）。程式碼修正已在 31296a7ed 完成，本輪程式碼無再異動。
- crates/oh-my-moda-cli/tests/sa035_agent.rs：相應將斷言從 stdout 改為 stderr（31296a7ed）。
- handoff/SA-035-agent.md：在 4e71a26f 因 merge-guard 退回被移除；本輪 82093c2bd 以 git checkout <merge-base> -- handoff/SA-035-agent.md 還原與主分支同一狀態，PR 對 handoff/ 無差異。
- docs/notes/swe/SA-035.md：補充 2026-12-27 swe-20262522 修正筆記（結果／根因／教訓）。

驗收條件（對齊 SA-035-merge-platform.md）：
- `ommd --agent demo --agents '{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}' --print "test"` 顯示 "Agent type: demo"（stderr），不因解析錯誤退出。
- 提供錯誤 JSON 時，程式回報 "Error loading agent definitions: ..."（stderr）並以非零退出。
- 未提供 --agent 或 --agents 時，程式顯示 "Agent type: default"（stderr）。

本機驗證：
- cargo check --workspace --tests：通過（exit 0）。
- cargo test -p oh-my-moda-cli --test boot1b_model / --test d105_classifier_retry / --test sa035_agent：與 31296a7ed 程式碼相同，前述三支測試皆通過（7/7、9/9、3/3）。
- d089_thinking::always_thinking_setting_enables_default_budget_and_env_zero_disables 失敗為預先存在缺陷（thinking budget 數字不符，與 --agent/--agents 占位無關），不在退回檔失敗項目內，依步驟 8 不在此 PR 修；CI 仍為最終判定。

純程式碼任務，非純文件；crates/ 無淨刪 >150 行情事。
