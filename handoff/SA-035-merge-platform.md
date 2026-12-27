**Task ID:** SA-035
**PR:** #882 https://github.com/wusung/oh-my-moda/pull/882
**分支：** SA-035-swe-20262504
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504
**Head：** 7d5d0099ac1b6d72cd4e7e49b7f65043d74ca16f
**標題：** SA-035: 實作 --agent / --agents 占位處理
**開立：** task_pr.py 2026-12-27 07:18:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-035
分支: SA-035-swe-20262504
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504/oh-my-moda
派工單路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262504/handoff/SA-035-swe-20262504.md

git log --oneline main..HEAD:
3cb896b71 SA-035: 實作 --agent / --agents 占位處理
b5397ed47 SA-035: 交接單回覆區（commit 3cb896b71、PR #882、測試結果）

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/main.rs：在 run 前呼叫 setup::apply_agent_cli，作為 --agent / --agents 占位處理入口（先於 tokio 執行階段與模型守門）。
- crates/oh-my-moda-cli/src/setup/agent_types.rs（新）：實作 apply_agent_cli，顯示 "Agent type: <type>"（預設 "default"）；--agents 為壞 JSON 時於 stderr 回報 "Error loading agent definitions: ..." 並以非零退出碼結束。
- crates/oh-my-moda-cli/src/setup.rs：註冊 agent_types 模組並 re-export apply_agent_cli。
- crates/oh-my-moda-cli/src/commands/default.rs：--print 路徑套用 args.agent 至 Agent（load 之後再驗證名稱），並將 --agents 載入錯誤訊息統一為 "Error loading agent definitions: ..."（AC 對齊）。
- crates/oh-my-moda-agent/src/subagent.rs：load_agent_types_from_json 支援兩種寫法：具 "name" 欄位的單一定義，與以代理名稱為 key 的物件（{"demo": {...}}，即 AC 範例寫法）。
- crates/oh-my-moda-cli/src/tests.rs：新增 agent_flags_parse 單元測試（參數解析）。
- crates/oh-my-moda-cli/tests/sa035_agent.rs（新）：黑箱測試三條，驗證 AC：無旗標顯示 "Agent type: demo" 預設；正確 JSON 顯示 "Agent type: demo" 不退出；壞 JSON 回報錯誤並非零退出。

驗收條件（皆已驗證通過）：
- `ommd --agent demo --agents '{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}' --print "test"` 顯示 "Agent type: demo"，不因解析錯誤退出。
- 提供錯誤 JSON 時，程式回報 "Error loading agent definitions: ..." 並退出。
- 未提供 --agent 或 --agents 時，程式顯示 "Agent type: default"。

驗證結果：
- cargo check -p oh-my-moda-config --tests：通過
- cargo test -p oh-my-moda-cli --lib 及 bin 單元測試：218 + 1 通過
- cargo test -p oh-my-moda-cli --test sa035_agent：3/3 通過；--test agents（迴歸）：8/8 通過
- cargo test -p oh-my-moda-agent --lib subagent：15/15 通過
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：exit code 0（全通過）
- module_lint：MODULE-LINT OK 1100（default.rs::run 行數已回收至基準）

純程式碼任務，非純文件；crates/ 無淨刪 >150 行情事。
