**Task ID:** SA-305
**PR:** #577 https://github.com/wusung/oh-my-moda/pull/577
**分支：** SA-305-swe-20262147
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147
**Head：** 65869d864e5972a24eef11a6e25ca25a8cfc4835
**標題：** SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供
**開立：** task_pr.py 2026-12-21 20:21:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供。

變更：
- 每個 MCP server 的 tools/list 結果以 mcp__<server>__<tool> 個別工具註冊並暴露給模型（名稱、description、inputSchema 取自 tools/list）
- server 啟動失敗或 tools/list 失敗時不註冊該 server 的工具，並在 --debug 與錯誤輸出寫明 server 名稱與原因
- 命名上限：moda 64（Anthropic 128），超過不註冊
- 保留 settings 參數級規則對個別 mcp__<server>__<tool> 工具生效（SA-272 不退步）
- 補測試：通用 mcp 工具 vs 個別工具暴露、tools/list 失敗不註冊、命名上限
- 將 Tool::name()/description() 改為回傳 String 以支援動態工具名稱

本地驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 僅預先存在的 auth 測試失敗（與 OMMD_AUTH_TOKEN 環境變數有關，與本 PR 無關），所有 MCP 相關測試通過。
