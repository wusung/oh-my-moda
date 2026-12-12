**Task ID:** SA-208
**PR:** #81 https://github.com/wusung/oh-my-moda/pull/81
**分支：** SA-208-swe-20261265
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
**Head：** b8b019c885a42a3d0a308d6f2aa1a38ea35f8321
**標題：** 修正 cargo build 編譯錯誤（jupyter install_kernel 缺 .await、未匯入 SinkExt/StreamExt、connect_async 傳 Url 非 &str；app.rs install_kernel 改 .await）
**開立：** task_pr.py 2026-12-12 23:45:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261265
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261269.md
退回單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md

本次修正（僅修本任務的 build 回歸，PR #81 重推，同一張 PR 更新後重新 review）：

CI FAIL run 48991833934（head 8666181b）：cargo build 失敗，合入 main 前擋下。靜態審查近三 commit 異動（jupyter.rs、app.rs、Cargo.toml），jupyter.rs 存在硬編譯錯誤：

1. install_kernel 呼叫 tokio::process::Command::status() 卻未 .await，並對 future 鏈 .context() → 編譯失敗；改為 async 並加 .await。
2. execute_cell 的 ws_stream.send / ws_stream.next 未匯入 futures::sink::SinkExt / futures::stream::StreamExt → E0599；補入 `use futures::{sink::SinkExt, stream::StreamExt};`。
3. connect_async(ws_url) 傳 url::Url，改為 connect_async(ws_url.as_str()) 傳 &str。
4. app.rs：install_kernel 改為 async 呼叫，加 .await。

未變更執行行為；未本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）。

git log --oneline main..HEAD:
b8b019c8 SA-208: 修正 cargo build 編譯錯誤（jupyter install_kernel 缺 .await、未匯入 SinkExt/StreamExt、connect_async 傳 Url 非 &str；app.rs install_kernel 改 .await）
8666181b SA-208: 修正 --jupyter-kernel 啟動 Jupyter 伺服器後 process 立即結束，伺服器無法保持運行（jupyter 新增 keep_alive() 等待 Ctrl-C，再正常關閉伺服器並釋放資源；app.rs --jupyter-kernel 分支不再立即 return，而為保持 process 存活直至 Ctrl-C）
f38901b4 SA-208: 修正 PR #81 review 失敗（jupyter.rs：create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達、解析 token、帶 --NotebookApp.token=、base_url 不硬編碼；execute_cell 改經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅為本地索引；app.rs 不以 std::process::exit(0) 結束，JupyterKernel drop 時執行 stop() 釋放資源；補 tokio-tungstenite/url 相依）
4daab805 SA-208: 實作 REQ-104 Jupyter Kernel 整合並新增 --jupyter-kernel 選項

驗收條件（REQ-104 / AC-104-01..05，與 PR #81 紀錄一致）：
- --jupyter-kernel 啟動伺服器後 process 保持運行，使用者可連線 Jupyter 伺服器；Ctrl-C 時正常關閉伺服器並釋放資源。
- 既有條件維持：execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request（不出現 REST POST /api/kernels/{id}/execute）；create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶認證參數、base_url 不硬編碼；app.rs 不以 std::process::exit(0) 結束。
- 未本機編譯、未寫 QA／測試報告、未合併、未移除 worktree。

不修退回檔標註「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件。
