**Task ID:** SA-208
**來源：** 任務分支 `SA-208-swe-20261249` 的 PR #65 CI FAIL（run 48863483961）（head 3d8cb8e32bb90c9f9aab3f17c3d63f2b09bb57ed），PR https://github.com/wusung/oh-my-moda/pull/65
**失敗項目**：CI FAIL（run 48863483961）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48863483961 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #65 CI FAIL（run 48900592402）（head 35d3794170fab2a2a4c65a7f5546d9c97e1a824a）
**來源：** 任務分支 `SA-208-swe-20261249` 的 PR #65 CI FAIL（run 48900592402）（head 35d3794170fab2a2a4c65a7f5546d9c97e1a824a），PR https://github.com/wusung/oh-my-moda/pull/65
**失敗項目**：CI FAIL（run 48900592402）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48900592402 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #65 CI FAIL（run 48934292172）（head ec3cefb50f2a1b77427a19d1888ff12be1a1bcf6）
**來源：** 任務分支 `SA-208-swe-20261249` 的 PR #65 CI FAIL（run 48934292172）（head ec3cefb50f2a1b77427a19d1888ff12be1a1bcf6），PR https://github.com/wusung/oh-my-moda/pull/65
**失敗項目**：CI FAIL（run 48934292172）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48934292172 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #81 review agent FAIL（head 4daab805d7c962e8d9c5809404b7ed32b8524dde）
**來源：** 任務分支 `SA-208-swe-20261265` 的 PR #81 review agent FAIL（head 4daab805d7c962e8d9c5809404b7ed32b8524dde），PR https://github.com/wusung/oh-my-moda/pull/81
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-208｜實作缺陷｜jupyter.rs `create_session` 以 `let _ =` 丟棄 POST /api/sessions 回應且不檢查 HTTP 狀態碼（錯誤被吞掉），亦不將建立的 kernel_id 寫回 self.kernel_id，導致 `execute_cell` 永遠以 "default" 執行，FR-104-04「建立工作階段→執行單元格」流程斷裂。
> SA-208｜實作缺陷｜`start_server` 僅以 sleep 2 秒假設伺服器已啟動，未驗證埠可達，亦未從伺服器輸出解析 token；啟動時未帶 `--NotebookApp.token=` / `--NoAuth` 等認證參數，預設 Jupyter Notebook 會啟用 token 認證，後續 /api/sessions 與 /api/kernels/* 請求無授權資訊，極可能 403；base_url 硬編碼 127.0.0.1:8888。
> SA-208｜實作缺陷｜app.rs 啟動伺服器後立即 `std::process::exit(0)`，`JupyterKernel` 被 drop 時不會執行 `stop()`（`std::process::exit` 不執行 destructor），server 子行程將孤兒化；AC-104-05「正確關閉伺服器並釋放資源」無法透過 `--jupyter-kernel` 觸達。
> SA-208｜需求待釐清｜`execute_cell` 呼叫 `/api/kernels/{id}/execute` 並以 `cell_index` 作請求體，非標準 Jupyter REST API（標準為 websocket `/api/kernels/{id}/channels`），需確認與環境中 Jupyter／mock 伺服器的協定一致性。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-12 22:45:22 PM —— dev 要做：依 REQ-104 修訂，execute_cell 必須透過 websocket `/api/kernels/{id}/channels` 發送 `execute_request`（含 `code` 與 `cell_index`），不得使用非標準 REST POST `/api/kernels/{id}/execute`；`cell_index` 僅作為本地 notebook 索引，不得作為協定請求體欄位；輸出必須透過 websocket 的 `execute_result`、`display_data`、`stream`、`error` 訊息接收。 dev 不做：不得使用 REST POST `/api/kernels/{id}/execute`；不得將 `cell_index` 作為協定請求體欄位。 REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-104-jupyter-kernel.md，commit 1efd2bb9。

## 重驗：PR #81 review agent FAIL（head f38901b47d3b760367776742a9e34978a3af65a3）
**來源：** 任務分支 `SA-208-swe-20261265` 的 PR #81 review agent FAIL（head f38901b47d3b760367776742a9e34978a3af65a3），PR https://github.com/wusung/oh-my-moda/pull/81
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-208｜實作缺陷｜--jupyter-kernel 啟動 Jupyter 伺服器後立即 return，async_main 結束時 JupyterKernel 被 drop，Drop 呼叫 child.kill() 終止伺服器子行程；伺服器未保持運行，使用者無法連線，功能無法使用。應在伺服器運行期間保持 process 存活。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #81 CI FAIL（run 48991833934）（head 8666181b850dc189f0074c83ec9b86a1a78f6251）
**來源：** 任務分支 `SA-208-swe-20261265` 的 PR #81 CI FAIL（run 48991833934）（head 8666181b850dc189f0074c83ec9b86a1a78f6251），PR https://github.com/wusung/oh-my-moda/pull/81
**失敗項目**：CI FAIL（run 48991833934）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48991833934 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #86 review agent FAIL（head 1d341e79bf2568bd0ba43ad15c414bc10a4eaca4）
**來源：** 任務分支 `SA-208-swe-20261249` 的 PR #86 review agent FAIL（head 1d341e79bf2568bd0ba43ad15c414bc10a4eaca4），PR https://github.com/wusung/oh-my-moda/pull/86
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-208｜實作缺陷｜start_server 將 base_url 組建為 `http://127.0.0.1:{port}/?token={token}`，create_session 再拼接 `{base_url}/api/sessions`，產出 `http://127.0.0.1:8888/?token=ommd-22b0/api/sessions`，路徑成 `/`，`/api/sessions` 被吞入查詢字串，Jupyter 回 404，create_session 無法建立工作階段並寫回 kernel_id，FR-104-04 / AC-104-03「建立工作階段→執行單元格」流程斷裂。
> SA-208｜實作缺陷｜execute_cell 建立 execute_request 時 `"content": {"code": "", …}` 固定為空字串，且不讀取 notebook_path 中對應 cell_index 的單元格原始碼，實際不會執行指定 notebook 單元格的程式碼，AC-104-03 / FR-104-04 無法達成。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #86 review agent FAIL（head 66d3e6628e6551acdde6bd6c938971776fe63e1a）
**來源：** 任務分支 `SA-208-swe-20261249` 的 PR #86 review agent FAIL（head 66d3e6628e6551acdde6bd6c938971776fe63e1a），PR https://github.com/wusung/oh-my-moda/pull/86
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-208｜實作缺陷｜app.rs 的 --jupyter-kernel 分支以 `std::process::exit(0)` / `exit(1)` 結束，違反驗收條件「app.rs 不以 std::process::exit(0) 結束」；`exit` 繞過 Destructor，錯誤路徑下 Jupyter 伺服器子行程可能未釋放，與「JupyterKernel drop 時執行 stop() 釋放資源」衝突。其餘 REQ-104/AC-104-01..05 項（--jupyter-kernel 參數、create_session HTTP 狀態碼與 kernel_id 寫回、start_server 埠驗證與非硬編碼 base_url、execute_cell 經 websocket /api/kernels/{id}/channels、cell_index 僅本地索引、lib.rs/Cargo.toml/args.rs 接線）均符合；checks.md 衝突標記、備份暫存檔、scripts／hooks／AGENTS.md、憑證檢查皆無問題。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #86 CI FAIL（run 49013460062）（head 9b3ddb7e6265c4dd3b3ab9bbaa1dd92dde98d755）
**來源：** 任務分支 `SA-208-swe-20261249` 的 PR #86 CI FAIL（run 49013460062）（head 9b3ddb7e6265c4dd3b3ab9bbaa1dd92dde98d755），PR https://github.com/wusung/oh-my-moda/pull/86
**失敗項目**：CI FAIL（run 49013460062）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49013460062 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #150 merge-guard FAIL（head feab5d8c87cfd0b19c44ed009b5abfae7067105e）
**來源：** 任務分支 `SA-208-boot3-hooks-fmt` 的 PR #150 merge-guard FAIL（head feab5d8c87cfd0b19c44ed009b5abfae7067105e），PR https://github.com/wusung/oh-my-moda/pull/150
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/main.rs

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #150 與 main 衝突（head 0ecafc1b72310f4f3ee688622009db91abc6260a）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-208-boot3-hooks-fmt` 的 PR #150 與 main 衝突（head 0ecafc1b72310f4f3ee688622009db91abc6260a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #150 review agent FAIL（head 0ddf716690f29ddc52ea0e797c48cde208ca6050）
**來源：** 任務分支 `SA-208-boot3-hooks-fmt` 的 PR #150 review agent FAIL（head 0ddf716690f29ddc52ea0e797c48cde208ca6050），PR https://github.com/wusung/oh-my-moda/pull/150
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-208｜實作缺陷｜`--jupyter-kernel` 旗標未傳至建立 Agent 的路徑:interactive.rs（互動模式）與 default.rs（--print）的 load_settings 呼叫站未寫入 settings.jupyter_kernel，僅 app.rs 三個非代理人路徑（list_models／--model 驗證／device_code_flow）寫入，故 JupyterTool 永不註冊，不滿足 REQ-104 AC-104-01（給定 --jupyter-kernel 應啟用 Jupyter 整合模式）；JupyterTool 亦僅回傳模擬結果，未實作要求的 websocket `/api/kernels/{id}/channels` 核心操作，不符合 AC-104-02..05。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #150 與 main 衝突（head 0b2c8394a5665c390b89b495f14fbb1d46c135f2）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-208-boot3-hooks-fmt` 的 PR #150 與 main 衝突（head 0b2c8394a5665c390b89b495f14fbb1d46c135f2），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #150 CI FAIL（run 49717759999）（head 9e4c19ec00fe6a0f058aa71f692639106a091ad1）
**來源：** 任務分支 `SA-208-boot3-hooks-fmt` 的 PR #150 CI FAIL（run 49717759999）（head 9e4c19ec00fe6a0f058aa71f692639106a091ad1），PR https://github.com/wusung/oh-my-moda/pull/150
**失敗項目**：CI FAIL（run 49717759999）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49717759999 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #150 與 main 衝突（head 51003255b72e77f6f89a8fe39deedfd3b57d277a）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-208-boot3-hooks-fmt` 的 PR #150 與 main 衝突（head 51003255b72e77f6f89a8fe39deedfd3b57d277a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
