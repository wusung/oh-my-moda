**Task ID:** SA-208
**PR:** #150 https://github.com/wusung/oh-my-moda/pull/150
**分支：** SA-208-boot3-hooks-fmt
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
**Head：** 1345c17126cda2fe63ec0d6c8c596630913cba79
**標題：** 修正 PR #150 review 失敗，完成 Jupyter kernel 條件註冊與真實 websocket 操作
**開立：** task_pr.py 2026-12-15 08:25:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-208
分支：SA-208-boot3-hooks-fmt
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261377.md
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md（PR #150 review agent FAIL；--jupyter-kernel 未寫入互動與 --print 路徑，JupyterTool 僅回硬編碼模擬結果）

本次修正：
1. interactive.rs 與 commands/default.rs 的 load_settings 寫回 settings.jupyter_kernel = args.jupyter_kernel，使 Agent::new 能條件註冊 JupyterTool（AC-104-01）。
2. JupyterTool 重寫為以 Arc<Mutex<JupyterSession>> 管理，實作 install/start_server/create_session/execute_cell/shutdown_server，經 websocket /api/kernels/{id}/channels 傳送 execute_request（code 不含 cell_index），解析 stream/execute_result/display_data/error 與 status idle，結束前傳送 Close(None)（AC-104-02..05）。
3. 新增 tool/jupyter/tests.rs 六項單元測試（schema、wire message、mock server execute、shutdown 無伺服器、URL 解析、read_cell_code），皆通過。
4. Cargo.toml 新增 tokio-tungstenite / tungstenite 相依。
5. `git merge main` 並解決 agent.rs / tool/mod.rs import 衝突（保留 JupyterTool，併入 EnterWorktreeTool/ExitWorktreeTool 與 worktree_access）。
6. docs/notes/swe/SA-208.md 附記 2026-12-15 swe-20261377 結果／根因／教訓。

git log --oneline main..HEAD：
1345c171 SA-208: 合並 main 並解決 agent.rs / tool/mod.rs import 衝突
7c975bc0 SA-208: 修正 PR #150 review 失敗，完成 Jupyter kernel 條件註冊與真實 websocket 操作
0ddf7166 SA-208: 合入 main 並解決 PR #150 分支衝突，保留 --jupyter-kernel 與 Jupyter kernel 整合
0ecafc1b SA-208: 刪除 workspace 根未編譯殘留檔 oh-my-moda/main.rs（修 merge-guard FAIL）
feab5d8c fmt: rustfmt boot3_hooks.rs test formatting (no behavior change)
40761127 SA-208-swe-ommd: Add --jupyter-kernel flag to enable Jupyter integration mode
f546a820 SA-208-swe-ommd: Add Jupyter kernel support
bdbcfed7 SA-208-swe-ommd: Implement Jupyter kernel integration for REQ-104-jupyter-kernel.md

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/tool/jupyter.rs：JupyterTool 重寫，實作真實 Jupyter kernel websocket 操作（REQ-104 AC-104-02..05）。
- crates/oh-my-moda-agent/src/tool/jupyter/tests.rs：新增六項單元測試。
- crates/oh-my-moda-agent/Cargo.toml：新增 tokio-tungstenite / tungstenite 相依。
- crates/oh-my-moda-cli/src/interactive.rs：load_settings 寫回 settings.jupyter_kernel（互動模式含 slash handler）。
- crates/oh-my-moda-cli/src/commands/default.rs：load_settings 寫回 settings.jupyter_kernel（--print 路徑）。
- crates/oh-my-moda-agent/src/agent.rs：合併 main 衝突，保留 JupyterTool import 與 jupyter_kernel 條件註冊。
- crates/oh-my-moda-agent/src/tool/mod.rs：合併 main 衝突，增 jupyter、exit_worktree_tool、worktree_access 模組與匯出。
- docs/notes/swe/SA-208.md：新增本輪筆記。

驗收條件：cargo check --workspace --tests 通過；cargo test -p oh-my-moda-agent jupyter --lib 6/6 通過；cargo test --workspace --no-fail-fast 零失敗。AC-104-01 條件註冊已滿足；AC-104-02..05 websocket 核心操作已以 mock 伺服器測試證實。
本次修改不含金鑰或憑證。
