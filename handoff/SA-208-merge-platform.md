**Task ID:** SA-208
**PR:** #65 https://github.com/wusung/oh-my-moda/pull/65
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** cb2280efa9c89d6236c04579067a8faee96126ae
**標題：** Jupyter kernel integration (--jupyter-kernel; REQ-104)
**開立：** task_pr.py 2026-12-12 16:07:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261259.md

PR #65 CI 三度失敗（run 48863483961、48900592402、48934292172），cargo build 編譯失敗，合入 main 前擋下。本次於原分支修正並重推，同一張 PR 更新、重新 review。

本次修正與原因：
- 剩餘編譯錯誤：crates/oh-my-moda-agent/src/jupyter_kernel.rs 中 start_server 與 stop_server 取 &self，卻分別寫入 self.base_url = ... 與 self.base_url.clear()，Rust 拒絕透過共享引用變更欄位（error[E0594]）。前兩次修正（35d37941 Command 參數型別、ec3cefb5 app.rs Arc import）未碰到此錯，故 CI 於 head ec3cefb5 仍 build 失敗。
- 修正：run/start_server/stop_server/restart_server 改取 &mut self；app.rs 改用 let mut handler。只修本任務的問題，不碰其他檔案。

git log --oneline main..HEAD:
cb2280ef SA-208: 修正 Jupyter 執行器方法透過 &self 變更 base_url 欄位（E0594 導致 cargo build 編譯失敗）
ec3cefb5 SA-208: 修正 app.rs 缺少 std::sync::Arc 導致 cargo build 編譯失敗
35d37941 SA-208: 修正 Jupyter notebook 啟動參數陣列混用 &str 與 &String 導致 cargo build 編譯失敗
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)

驗收條件：REQ-104 AC-104-01～AC-104-06，以 GitHub Actions cargo check --workspace（ci.yml build-test job，cargo build --workspace）判定。不跑本機 cargo test（cargo 閘門擋本機編譯）。
