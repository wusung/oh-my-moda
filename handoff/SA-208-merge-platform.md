**Task ID:** SA-208
**PR:** #86 https://github.com/wusung/oh-my-moda/pull/86
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** 1d341e79bf2568bd0ba43ad15c414bc10a4eaca4
**標題：** SA-208: 依 REQ-104 重寫 Jupyter 執行器（create_session 寫回 kernel_id、start_server 驗證埠並帶 token、execute_cell 改 websocket、Drop 釋放資源）
**開立：** task_pr.py 2026-12-13 02:23:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261271.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md

本次修正（依 SA-208-verify-fail.md 與 REQ-104，在原分支 SA-208-swe-20261249 重推，不另開新分支、不關閉 PR；PR #65/#81 視此分支）：

1. crates/oh-my-moda-agent/src/jupyter_kernel.rs：新增 kernel_id / token 欄位。
   - create_session：POST /api/sessions，檢查 HTTP 狀態碼（非成功回傳錯誤，不以 `let _=` 丟棄回應），解析 kernel.id 並寫回 self.kernel_id，供 execute_cell 使用（原缺陷導致 execute_cell 永遠以 "default" 執行，FR-104-04 流程斷裂）。
   - start_server：啟動時帶 `--NotebookApp.token=` 認證參數，避免 Jupyter 預設 token 認證導致後續 /api/sessions 與 /api/kernels/* 請求 403；輪詢 TCP 埠驗證伺服器真正就緒（不只是 sleep）；base_url 從實際監聽埠與 token 組合，不硬編碼 127.0.0.1:8888。
   - execute_cell：經 websocket /api/kernels/{id}/channels 發送 execute_request（含 code 與 cell_index），不使用非標準 REST POST /api/kernels/{id}/execute；cell_index 僅作為本地 notebook 索引，不進協定請求體；輸出透過 websocket 的 execute_result / display_data / stream / error 訊息接收。
   - JupyterKernel 實作 Drop，drop 時呼叫 stop_server 終止子行程並釋放資源（避免伺服器孤兒化；AC-104-05）。
   - run() 加入 tokio::signal::ctrl_c() 處理，Ctrl-C 時先 stop_server 再正常退出；--jupyter-kernel 啟動後 process 保持運行，使用者可連線 Jupyter 伺服器（AC-104-01）。

2. crates/oh-my-moda-agent/Cargo.toml：新增 tokio-tungstenite 依賴（websocket 連線所需）。

僅修本任務的問題（見 SA-208-verify-fail.md）。未在本機編譯（cargo 閘門擋 build/check/test，由 GitHub Actions 判定）。未寫 QA／測試報告、未合併、未移除 worktree。

git log --oneline main..HEAD:
1d341e79 SA-208: 依 REQ-104 重寫 Jupyter 執行器（create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 帶 --NotebookApp.token=、輪詢驗證埠可達、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；JupyterKernel Drop 時 stop_server 釋放資源；run() 加 Ctrl-C 正常關閉）
cb2280ef SA-208: 修正 Jupyter 執行器方法透過 &self 變更 base_url 欄位（E0594 導致 cargo build 編譯失敗）
ec3cefb5 SA-208: 修正 app.rs 缺少 std::sync::Arc 導致 cargo build 編譯失敗
35d37941 SA-208: 修正 Jupyter notebook 啟動參數陣列混用 &str 與 &String 導致 cargo build 編譯失敗
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)

驗收條件（REQ-104 / AC-104-01..05）：
- --jupyter-kernel 啟動伺服器後 process 保持運行，使用者可連線 Jupyter 伺服器；Ctrl-C 時正常關閉伺服器並釋放資源。
- 既有條件維持：create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶認證參數、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；app.rs 不以 std::process::exit(0) 結束，JupyterKernel drop 時執行 stop() 釋放資源。
- 未本機編譯、未寫 QA／測試報告、未合併、未移除 worktree。
