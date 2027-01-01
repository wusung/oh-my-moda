**Task ID:** SA-145
**PR:** #1215 https://github.com/wusung/oh-my-moda/pull/1215
**分支：** SA-145-swe-20262984
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-20262984
**Head：** 67bc3359d6a8e493c9a4f8964d81143a8abd2f4f
**標題：** plugin validate 列出外掛提供與執行的內容
**開立：** task_pr.py 2027-01-01 20:41:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-145
Branch: SA-145-swe-20262984
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-20262984
Dispatch: handoff/SA-145-swe-20262984.md

## 變更
`ommd plugin validate` 新增輸出 Provides / Runs / Hosts 三段，對齊 Claude Code 2.1.358，不改變既有 validate 退出碼與錯誤判定（--strict 不變）。

commit（main..HEAD）：
- c48a7c2703 SA-145: 輸出 plugin validate Provides 與 Runs 區段（catalog 接線，不改退出碼）
- 66d1479219 SA-145: 新增 plugin validate Provides/Runs/Hosts 資料收集模組（catalog，不輸出）
- 9724208430 SA-145: 輸出 plugin validate Provides 與 Runs 區段（catalog 接線，不改退出碼）
- a5059af9df SA-145: 新增 plugin validate Provides/Runs/Hosts 資料收集模組（catalog，不輸出）
- 8e1d21302e SA-145: 輸出 plugin validate Hosts 區段（catalog 接線，不改退出碼）
- de66e07c3f SA-145: 新增 plugin validate Provides/Runs/Hosts 整合測試
- 67bc3359d6 SA-145: 更新 plugin validate 使用說明（Provides/Runs/Hosts，v0.12.0 起尚未出版）

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/plugin/validate/catalog.rs（新）：蒐集 hooks/mcp/skills/commands/env/inlineShell/hosts，僅讀檔、不執行、不連線
- crates/oh-my-moda-cli/src/commands/plugin/validate/output.rs（新＋修）：渲染三段區段，Hosts 無主機時不輸出 Hosts: 行
- crates/oh-my-moda-cli/src/commands/plugin/validate.rs（修）：目錄（非 marketplace）輸出 Provides/Runs/Hosts
- crates/oh-my-moda-cli/tests/it/sa145_validate_runs.rs（新）：AC-136-01/02/03/04
- crates/oh-my-moda-cli/tests/it/main.rs（修）：註冊 sa145_validate_runs
- docs/usage.md（修）：記錄 Provides/Runs/Hosts，標 v0.12.0 起尚未出版

驗收條件：
- AC-136-01：fixture 含 hook 指令、MCP 伺服器（帶 env）與 inline shell → Provides 列 hook/MCP，Runs 列 env 鍵名與 inline shell；env 值不洩漏
- AC-136-02：無點名 → 明確空 Runs 區段，退出碼 0
- AC-136-03：marketplace 目錄不出 Provides/Runs/Hosts
- AC-136-04：不執行命令、不連線（僅讀檔）

module_lint 與 cargo-limit check 在每個 commit 前已通過；本地 cargo 由專案閘門路由至 GitHub Actions（2026-12-10），CI 為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
