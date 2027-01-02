**Task ID:** SA-352
**PR:** #1247 https://github.com/wusung/oh-my-moda/pull/1247
**分支：** SA-352-swe-20263127
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-352-swe-20263127
**Head：** b5e1e8b72ceb370f7f85053fbf89ab81c0728fe8
**標題：** SA-352: MCP 提示命令 /mcp__伺服器__提示
**開立：** task_pr.py 2027-01-02 19:47:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-352
Branch: SA-352-swe-20263127
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-352-swe-20263127/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-352-swe-20263127.md

Commits (main..HEAD):
- 3a4c002764 SA-352: mcp 協定層 prompts/list 與 prompts/get
- 93d963beaa SA-352: cli 與互動模式 /mcp__伺服器__提示 執行
- c2b2a36247 SA-352: /mcp__伺服器__提示 整合測試與撞名擋下
- 309c28db4c SA-352: docs 使用說明與 SWE 筆記
- a9c64a9bdc SA-352: -p MCP 提示在 MCP 附加後再攔截
- 7b208c910b SA-352: 修正 -p MCP 提示參數截位與測試斷言
- 9298a11448 SA-352: 修正 split_prompt_name 去除多餘的 mcp__ 前綴判斷
- fb5699bb09 SA-352: 修正測試模型 env 欄位必須為字串
- 98882892ea SA-352: 修正 MCP 提示測試失敗（拆分參數、-p 模式、env 字串、原始伺服器名）
- 85c7edb76b SA-352: 修正 MCP 提示測試（stub 讀 STUB_PROMPTS、wait_for_prompts 用原始伺服器名、ac11 斷言）
- b5e1e8b72c SA-352: 修正 run_prompt_command 錯誤訊息中的下劃線數量（__ 而非 ___）

Files changed:
- crates/oh-my-moda-agent/src/tool/mcp/prompts/mod.rs: 加入 prompt_server_and_name，修正錯誤訊息格式字串的下劃線數量
- crates/oh-my-moda-cli/src/commands/default.rs: 將 print_mcp_prompt::handle 呼叫移到 register_mcp_tools 之後；傳入 safe_mode
- crates/oh-my-moda-cli/src/commands/default/print_mcp_prompt.rs: split_prompt_name 取第一個空白分隔 token 作為提示名稱；rest 跳過提示名稱；使用 prompt_server_and_name 取得原始伺服器/提示名稱；新增 safe_mode 參數（安全模式視為一般文字）
- crates/oh-my-moda-cli/src/interactive/mcp_prompt.rs: 同樣修正 split_prompt_name、rest、prompt_server_and_name
- crates/oh-my-moda-cli/tests/it/sa352_mcp_prompts.rs: 整合測試（AC-314-06～15 除 08）
- crates/oh-my-moda-cli/tests/it/sa352_support/mod.rs: 測試 harness 改用 -p 模式，避免互動模式競態
- crates/oh-my-moda-cli/tests/fixtures/sa352_mcp_server.py: stub list_prompts 讀取 STUB_PROMPTS（支援字串名稱或定義物件）

驗收條件：
- quick_test test oh-my-moda-cli sa352_: QUICK PASS，17 項全過
- quick_test test oh-my-moda-agent --lib: QUICK PASS，1853 項全過
- quick_test test oh-my-moda-cli sa416_: QUICK PASS，13 項全過（迴歸）
- module_lint: MODULE-LINT OK 1730

No new spawn entry points added (callsites.json unchanged).
