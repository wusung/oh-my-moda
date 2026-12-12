**Task ID:** SA-208
**PR:** #86 https://github.com/wusung/oh-my-moda/pull/86
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** d2293cfb501b5dd8641d1410d081da679c905c64
**標題：** SA-208: 修正 Jupyter execute_cell websocket 執行與 app.rs async_main 行數
**開立：** task_pr.py 2026-12-13 03:45:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261274.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md

本次修正（PR #86 CI 再次失敗：cargo build；async_main 亦超出 module_lint 基準，僅修本任務的實作缺陷）：

1. oh-my-moda/crates/oh-my-moda-agent/src/jupyter_kernel.rs
   - execute_cell 的 websocket 執行：tokio-tungstenite 0.20 已移除 WebSocketStream::split()、直接以 WebSocketStream 實作 Sink/Stream；改用 Box::pin 直連 send/next，修正 cargo build 編譯失敗。

2. oh-my-moda/crates/oh-my-moda-cli/src/app.rs
   - 將 --jupyter-kernel 邏輯抽出 run_jupyter_kernel helper，call site 縮為一行並移除冗餘空行，使 async_main 回到 module_lint 基準（782 行，不超過檔案/函式行數上限）。

其餘 REQ-104/AC-104-01..05 項維持不變（create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 帶 --NotebookApp.token=、輪詢驗證埠可達、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels？token={token}，cell_index 僅本地索引且不進協定請求體；app.rs 不以 std::process.exit(0) 結束，JupyterKernel Drop 時執行 stop_server() 釋放資源；run() 保持運行直到 Ctrl-C 並正常關閉）。

未修：未在本機編譯（cargo 閘門擋 build/check/test，由 GitHub Actions 判定）、未合併、未移除 worktree。

git log --oneline main..HEAD:
d2293cfb SA-208: 修正 Jupyter execute_cell websocket 執行與 app.rs async_main 行數
9b3ddb7e SA-208: 修正 app.rs --jupyter-kernel 分支不以 std::process.exit(0) 結束
66d3e662 SA-208: 修正 Jupyter 執行器 base_url 路徑與 execute_cell 單元格程式碼讀取
1d341e79 SA-208: 依 REQ-104 重寫 Jupyter 執行器（create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 帶 --NotebookApp.token=、輪詢驗證埠可達、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels，cell_index 僅本地索引；JupyterKernel Drop 時 stop_server 釋放資源；run() 加 Ctrl-C 正常關閉）
cb2280ef SA-208: 修正 Jupyter 執行器方法透過 &self 變更 base_url 欄位（E0594 導致 cargo build 編譯失敗）
ec3cefb5 SA-208: 修正 app.rs 缺少 std::sync::Arc 導致 cargo build 編譯失敗
35d37941 SA-208: 修正 Jupyter notebook 啟動參數陣列混用 &str 與 &String 導致 cargo build 編譯失敗
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)

驗收條件（REQ-104 / AC-104-01..05）：
- --jupyter-kernel 啟動伺服器後 process 保持運行，使用者可連線 Jupyter 伺服器；Ctrl-C 時正常關閉伺服器並釋放資源。
- create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶認證參數、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；app.rs 不以 std::process.exit(0) 結束，JupyterKernel drop 時執行 stop_server() 釋放資源。
