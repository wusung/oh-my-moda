**Task ID:** MAIN-CI-fail-bac5952b8900
**來源：** main CI 失敗（run 53241450977，commit bac5952b89003e445e9b312fc19123d5467821a3），非 task PR 合入造成（主 tree 直接 commit）
**失敗項目**：CI FAIL 53241450977，job=build-test，FAILED sa376_mtls::endpoint_refuses_without_a_client_certificate（tests=1）

**根因（git log 06f0911fccb6..bac5952b8900）：**
p6 之後最相關的程式碼變更為 SA-116 合入 PR #1108（commit 69c5a3b276，Merge pull request #1108 from wusung/SA-116-swe-20262790），改動了 `input_queue.rs`、`goal_command.rs`、`goal_loop.rs`、`session_switch.rs`、`status_view.rs` 等 `-p` 模式核心檔案。失敗測試 `endpoint_refuses_without_a_client_certificate` 執行 `sandbox.run(&["-p", "go"])`，與 `-p` 模式行為相關，判定為 SA-116 引入的回歸，非偶發失敗。

**建議修正點：** SA-116 角色在原分支 `SA-116-swe-20262790` 修正 `sa376_mtls::endpoint_refuses_without_a_client_certificate` 失敗，本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open` 重推 PR。只修本任務的問題。

**分類：** 實作缺陷
