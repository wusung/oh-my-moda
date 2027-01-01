**Task ID:** D-120
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 review agent FAIL（head 385d091203454dec0322ba29636be8628804ffc7），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-120｜實作缺陷｜接回功能無法運作且既有續接退步:`IpcServer::bind` 丟掉 listener 後，`serve` 對同一路徑再綁定，必得 Address already in use（commands/background/ipc.rs `bind`／`serve`）；`attach` 移除 `--resume`，已結束或帶 prompt 啟動的工作階段無法續接（attach.rs `run`）；`--bg "<prompt>"` 不進 `background_run`（default.rs:293-302），AC-036-13、14 未達成。其餘缺陷見下方各段。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1131 review agent FAIL（head e075a9f794c176c50a2ced614acde5ba0fe7ec4e）
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 review agent FAIL（head e075a9f794c176c50a2ced614acde5ba0fe7ec4e），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-120｜實作缺陷｜背景行程淪為非背景行程:main 啟動即呼叫 take_link()（launch_paths.rs:21；trust.rs:54-60 移除 OMMD_BG_WORKER 並存入 LINK），但 BgIpc::new() 用 std::env::var("OMMD_BG_WORKER").is_ok() 判斷 is_background（PR.diff:351）→ 狀態:背景工作隊程收到需核准的工具呼叫 → 結果:prompt_answer.rs 非 TTY 路徑直接自動拒絕，不透過 IPC 等待 attach 回答，FR-036-12「不得自動核准、自動拒絕或逾時」未達成，AC-036-14/15 無法滿足（與同 PR 已將 record_id 改用 trust::link（default.rs:794）的做法矛盾）。
> D-120｜實作缺陷｜IpcServer 客戶端讀取用單一 local_line 累積 read_line 結果而不清空（PR.diff:444-451）→ 狀態:attach 連續送兩個 prompt → 結果:第二則訊息與第一則串聯後 serde_json 失敗，被靜默捨棄，第二個 prompt 不執行，FR-036-14/15 受損。
> D-120｜實作缺陷｜attach 在建立 IPC 連線前先 follow_log，且行程 is_alive() 時該函式不返回（PR.diff:194-195）→ 狀態:attach 到運行中或待命（idle/waiting）的背景行程 → 結果:attach 永遠卡在 follow_log，走不到 IpcClient 連線，不會接回同一行程，FR-036-14「行程仍在時 attach 連到同一個行程」未達成，AC-036-13/15 無法驗證。
> D-120｜實作缺陷｜單元測試 ipc_socket_path_is_under_store_dir 斷言 server.path().extension() == IPC_SUFFIX（".sock"）（PR.diff:637），但 Path::extension 回傳不含點的 "sock" → 斷言必假 → cargo test 失敗，不滿足 CI 必要規範。
> D-120｜實作缺陷｜ipc.rs 無條件使用 std::os::unix::fs::PermissionsExt（PR.diff:297），且 commands/background/mod.rs 以 pub(crate) mod ipc; 註冊、無 cfg(unix) 保護 → GitHub CI windows-latest 的 windows-build job（.github/workflows/ci.yml:628-633）編譯失敗。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1131 CI FAIL（run 53055060601）（head 6f4aeb91a328795389e16bb9308a0c5f6a9ed408）
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 CI FAIL（run 53055060601）（head 6f4aeb91a328795389e16bb9308a0c5f6a9ed408），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：CI FAIL（run 53055060601）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53055060601 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1131 review agent FAIL（head 6f4aeb91a328795389e16bb9308a0c5f6a9ed408）
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 review agent FAIL（head 6f4aeb91a328795389e16bb9308a0c5f6a9ed408），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-120｜實作缺陷｜Windows `cargo build --workspace` 編譯失敗:`oh-my-moda/crates/oh-my-moda-cli/src/commands/background/ipc.rs:346` `use tokio::net::unix::OwnedWriteHalf;` 與 `:347` `use tokio::net::UnixListener;` 未以 `#[cfg(unix)]` 保護，而 `oh-my-moda/crates/oh-my-moda-cli/src/commands/background/mod.rs` 以 `pub(crate) mod ipc;` 無條件註冊該模組；在 windows-latest 上執行 `cargo build --workspace`（`.github/workflows/ci.yml:664-666`）會以 unresolved import（E0432）中斷編譯。輸入:windows-latest 上 `cargo build --workspace`；錯誤結果:`tokio::net:

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1131 CI FAIL（run 53062063159）（head 104e5aee3e2b1a1a2af383880a451b5ded2e1838）
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 CI FAIL（run 53062063159）（head 104e5aee3e2b1a1a2af383880a451b5ded2e1838），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：CI FAIL（run 53062063159）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53062063159 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1131 CI FAIL（run 53078678715）（head ede716ec452401d29530e625cca5e401714aedb0）
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 CI FAIL（run 53078678715）（head ede716ec452401d29530e625cca5e401714aedb0），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：CI FAIL（run 53078678715）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53078678715 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1131 review agent FAIL（head 970095a61fe091af7a728faa934a6b33cd708868）
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 review agent FAIL（head 970095a61fe091af7a728faa934a6b33cd708868），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-120｜實作缺陷｜Windows `cargo build --workspace` 編譯失敗:`oh-my-moda/crates/oh-my-moda-cli/src/commands/background/ipc.rs` `exchange()`（約第 321 行；內部 `tokio::net::UnixStream::connect` 約第 322 行）未以 `#[cfg(unix)]` 保護，而 `oh-my-moda/crates/oh-my-moda-cli/src/commands/background/mod.rs` 將 `pub(crate) mod ipc` 無條件註冊。CI `windows-build` 對程式碼變更會執行 `cargo build --workspace`，於 Windows 回 `unresolved name tokio::net::UnixStream`，違反專案守則「所有 unix-only API 須以 #[cfg(unix)] 保護」（本 PR 先前 commit 曾就同類問題退回過）。修正:給 `exchange` 加 `#

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
