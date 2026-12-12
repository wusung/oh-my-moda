**Task ID:** SA-208
**PR:** #86 https://github.com/wusung/oh-my-moda/pull/86
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** 9b3ddb7e6265c4dd3b3ab9bbaa1dd92dde98d755
**標題：** SA-208: 修正 app.rs --jupyter-kernel 分支不以 std::process.exit(0) 結束（Drop 釋放 Jupyter 資源）
**開立：** task_pr.py 2026-12-13 03:00:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261273.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md

本次修正（PR #86 review 缺陷，依 SA-208-verify-fail.md 與 REQ-104，僅修本任務的實作缺陷）：

1. oh-my-moda/crates/oh-my-moda-cli/src/app.rs
   - --jupyter-kernel 分支：handler.run() 正常返回時用 return，錯誤時印錯誤訊息後同樣 return，不再呼叫 std::process.exit(0)/exit(1)。run() 內於 Ctrl-C 時停止伺服器並呼叫 stop_server()；handler 離開作用域時 Drop 會再次執行 stop_server() 釋放子行程資源（保險），不以 exit 繞過 Destructor（AC-104-05、「app.rs 不以 std::process.exit(0) 結束」）。

其餘 REQ-104/AC-104-01..05 項維持不變：create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶 --NotebookApp.token=，base_url 僅以實際埠組合（http://127.0.0.1:{port}），非硬編碼；execute_cell 從 notebook_path 讀取 cell_index 單元格 source 作為 content.code，經 websocket /api/kernels/{id}/channels?token={token} 發送 execute_request，cell_index 僅本地索引且不進協定請求體；輸出經 execute_result/display_data/stream/error 訊息接收；run() 保持運行直到 Ctrl-C 並正常關閉。

未修：未在本機編譯（cargo 閘門擋 build/check/test，由 GitHub Actions 判定）、未寫 QA／測試報告、未合併、未移除 worktree。verify-fail 註明「屬其他任務／阻塞於其他 REQ」的條件不實作。

git log --oneline main..HEAD:
9b3ddb7e SA-208: 修正 app.rs --jupyter-kernel 分支不以 std::process.exit(0) 結束
66d3e662 SA-208: 修正 Jupyter 執行器 base_url 路徑與 execute_cell 單元格程式碼讀取
1d341e79 SA-208: 依 REQ-104 重寫 Jupyter 執行器（create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 帶 --NotebookApp.token=、輪詢驗證埠可達、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；JupyterKernel Drop 時 stop_server 釋放資源；run() 加 Ctrl-C 正常關閉）
cb2280ef SA-208: 修正 Jupyter 執行器方法透過 &self 變更 base_url 欄位（E0594 導致 cargo build 編譯失敗）
ec3cefb5 SA-208: 修正 app.rs 缺少 std::sync::Arc 導致 cargo build 編譯失敗
35d37941 SA-208: 修正 Jupyter notebook 啟動參數陣列混用 &str 與 &String 導致 cargo build 編譯失敗
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)

驗收條件（REQ-104 / AC-104-01..05）：
- --jupyter-kernel 啟動伺服器後 process 保持運行，使用者可連線 Jupyter 伺服器；Ctrl-C 時正常關閉伺服器並釋放資源。
- create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶認證參數、base_url 不硬編碼；execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅本地索引；app.rs 不以 std::process.exit(0) 結束，JupyterKernel drop 時執行 stop_server() 釋放資源。
