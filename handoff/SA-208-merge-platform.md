**Task ID:** SA-208
**PR:** #86 https://github.com/wusung/oh-my-moda/pull/86
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** 66d3e6628e6551acdde6bd6c938971776fe63e1a
**標題：** SA-208: 依 REQ-104 重寫 Jupyter 執行器（create_session 寫回 kernel_id、start_server 驗證埠並帶 token、execute_cell 改 websocket、Drop 釋放資源）
**開立：** task_pr.py 2026-12-13 02:38:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-202672.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md

本次修正（依 SA-208-verify-fail.md PR #86 review 缺陷與 REQ-104，在原分支 SA-208-swe-20261249 重推，不另開新分支、不關閉 PR；PR #65/#81/#86 視此分支）：

1. crates/oh-my-moda-agent/src/jupyter_kernel.rs
   - start_server：base_url 僅組 actual port（http://127.0.0.1:{port}），token 不再放進查詢字串，避免
     create_session 拼 /api/sessions 時產生 http://127.0.0.1:8888/?token=ommd-.../api/sessions，
     路徑被吞入查詢字串導致 404，create_session 無法建立工作階段並寫回 kernel_id（PR #86 review 缺陷）。
   - create_session：請求 URL 改為 {base_url}/api/sessions?token={token}，並檢查 HTTP 狀態碼、非成功回傳錯誤，
     解析 kernel.id 寫回 self.kernel_id（FR-104-04）。
   - execute_cell：從 notebook_path 讀取 cell_index 對應單元格的 source（字串或陣列）作為
     execute_request content.code，不再固定空字串（PR #86 review 缺陷、AC-104-03 / FR-104-04）；
     cell_index 僅作本地 notebook 索引，不進協定請求體；經 websocket /api/kernels/{id}/channels
     發送 execute_request，輸出透過 execute_result / display_data / stream / error 訊息接收（REQ-104 釐清）。
   - 新增 read_notebook_cell_source 輔助函式（越界/格式錯誤回傳錯誤，不靜默放過）。

未修：未在本機編譯（cargo 閘門擋 build/check/test，由 GitHub Actions 判定）、未寫 QA／測試報告、未合併、未移除 worktree。

git log --oneline main..HEAD:
66d3e662 SA-208: 修正 Jupyter 執行器 base_url 路徑與 execute_cell 單元格程式碼讀取
1d341e79 SA-208: 依 REQ-104 重寫 Jupyter 執行器（create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 帶 --NotebookApp.token=、輪詢驗證埠可達、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；JupyterKernel Drop 時 stop_server 釋放資源；run() 加 Ctrl-C 正常關閉）
cb2280ef SA-208: 修正 Jupyter 執行器方法透過 &self 變更 base_url 欄位（E0594 導致 cargo build 編譯失敗）
ec3cefb5 SA-208: 修正 app.rs 缺少 std::sync::Arc 導致 cargo build 編譯失敗
35d37941 SA-208: 修正 Jupyter notebook 啟動參數陣列混用 &str 與 &String 導致 cargo build 編譯失敗
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)

驗收條件（REQ-104 / AC-104-01..05）：
- --jupyter-kernel 啟動伺服器後 process 保持運行，使用者可連線 Jupyter 伺服器；Ctrl-C 時正常關閉伺服器並釋放資源。
- 既有條件維持：create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶認證參數、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；app.rs 不以 std::process::exit(0) 結束，JupyterKernel drop 時執行 stop() 釋放資源。
