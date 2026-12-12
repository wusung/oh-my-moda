**Task ID:** SA-208
**PR:** #81 https://github.com/wusung/oh-my-moda/pull/81
**分支：** SA-208-swe-20261265
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
**Head：** f38901b47d3b760367776742a9e34978a3af65a3
**標題：** SA-208: 修正 PR #81 review 失敗（jupyter 執行協定一致性、start_server 埠可達與認證、app.rs 不提前 exit）
**開立：** task_pr.py 2026-12-12 23:07:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261265（來自 main）
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261267.md
退回單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md
Head (40 位): f38901b47d3b760367776742a9e34978a3af65a3

git log --oneline main..HEAD:
f38901b4 SA-208: 修正 PR #81 review 失敗（jupyter.rs：create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達、解析 token、帶 --NotebookApp.token=、base_url 不硬編碼；execute_cell 改經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅為本地索引；app.rs 不以 std::process::exit(0) 結束，JupyterKernel drop 時執行 stop() 釋放資源；補 tokio-tungstenite/url 相依）

改了哪些檔與原因：
1. crates/oh-my-moda-agent/src/jupyter.rs
   - create_session：檢查 POST /api/sessions HTTP 狀態碼（非成功則錯誤），並將回傳 kernel.id 寫回 self.kernel_id，避免 execute_cell 永遠以 "default" 執行（FR-104-04 流程斷裂）。
   - start_server：帶 --NotebookApp.token=（空 token，不啟用 token 認證）；從伺服器 stderr 解析實際監聽埠與 token（base_url 不再硬編碼 127.0.0.1:8888）；啟動後以 TcpStream 驗證埠可達，取代 blind sleep 2 秒。
   - execute_cell：改經標準 Jupyter Notebook 協定 websocket /api/kernels/{id}/channels 發送 execute_request（內含 code），不再使用非標準 REST POST /api/kernels/{id}/execute；cell_index 僅作為本地 notebook 索引，不進協定請求體；輸出透過 execute_result/display_data/stream/error 訊息接收。
   - 新增 Drop：JupyterKernel 被 drop 時殺掉伺服器子行程，釋放資源（AC-104-05）。
   - 補相依 tokio-tungstenite、url（workspace + agent crate）。
2. crates/oh-my-moda-cli/src/app.rs
   - --jupyter-kernel 分支不再 std::process::exit(0)，改為 return，讓 async_main 正常返回，JupyterKernel drop 時執行 stop() 關閉伺服器、釋放資源（AC-104-05）。
3. Cargo.toml（workspace）與 crates/oh-my-moda-agent/Cargo.toml：補 tokio-tungstenite 0.21（tokio-runtime）、url 2.5。

驗收條件（REQ-104 / AC-104-01..05）：
- execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，不出現 REST POST /api/kernels/{id}/execute。
- create_session 檢查 HTTP 狀態碼並寫回 kernel_id。
- start_server 驗證埠可達並帶認證參數（--NotebookApp.token=）、base_url 不硬編碼。
- app.rs 不以 std::process::exit(0) 結束。
- 未本機編譯（build/test 由 GitHub Actions 判定）、未寫 QA/測試報告、未合併、未移除 worktree。

不純文件，crates/ 無淨刪超過 150 行。
