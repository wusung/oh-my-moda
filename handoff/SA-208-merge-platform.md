**Task ID:** SA-208
**PR:** #81 https://github.com/wusung/oh-my-moda/pull/81
**分支：** SA-208-swe-20261265
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
**Head：** 8666181b850dc189f0074c83ec9b86a1a78f6251
**標題：** SA-208: 修正 PR #81 review 失敗（jupyter 執行協定一致性、start_server 埠可達與認證、app.rs 不提前 exit）
**開立：** task_pr.py 2026-12-12 23:30:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261265
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261268.md
退回單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md

本次修正（僅修本任務的實作缺陷，PR #81 最新退回：SA-208-verify-fail.md，head f38901b4）：

缺陷：--jupyter-kernel 啟動 Jupyter 伺服器後立即 return，async_main 結束時 JupyterKernel 被 drop，Drop 呼叫 child.kill() 終止伺服器子行程，伺服器未保持運行，使用者無法連線，功能無法使用。

1. crates/oh-my-moda-agent/src/jupyter.rs：新增 keep_alive()，等待 tokio::signal::ctrl_c()；收到後呼叫 stop() 刪除 kernel 並 kill 子行程，釋放資源（AC-104-05）。
2. crates/oh-my-moda-cli/src/app.rs：--jupyter-kernel 分支不再立即 return，改為呼叫 jupyter.keep_alive()，使 process 在伺服器運行期間保持存活，使用者可連線；Ctrl-C 後正常關閉伺服器，async_main 返回時 JupyterKernel drop 不再重複 kill。

驗收條件（REQ-104 / AC-104-01..05）：
- --jupyter-kernel 啟動伺服器後 process 保持運行，使用者可連線 Jupyter 伺服器；Ctrl-C 時正常關閉伺服器並釋放資源。
- 既有條件維持：execute_cell 經 websocket /api/kernels/{id}/channels 發送 execute_request（不出現 REST POST /api/kernels/{id}/execute）；create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達並帶認證參數、base_url 不硬編碼；app.rs 不以 std::process::exit(0) 結束。
- 未本機編譯（build／test 由 GitHub Actions 判定）、未寫 QA／測試報告、未合併、未移除 worktree。

git log --oneline main..HEAD:
8666181b SA-208: 修正 --jupyter-kernel 啟動 Jupyter 伺服器後 process 立即結束，伺服器無法保持運行（jupyter 新增 keep_alive() 等待 Ctrl-C，再正常關閉伺服器並釋放資源；app.rs --jupyter-kernel 分支不再立即 return，而為保持 process 存活直至 Ctrl-C）
f38901b4 SA-208: 修正 PR #81 review 失敗（jupyter.rs：create_session 檢查 HTTP 狀態碼並寫回 kernel_id；start_server 驗證埠可達、解析 token、帶 --NotebookApp.token=、base_url 不硬編碼；execute_cell 改經 websocket /api/kernels/{id}/channels 發送 execute_request，cell_index 僅為本地索引；app.rs 不以 std::process::exit(0) 結束，JupyterKernel drop 時執行 stop() 釋放資源；補 tokio-tungstenite/url 相依）
4daab805 SA-208: 實作 REQ-104 Jupyter Kernel 整合並新增 --jupyter-kernel 選項
