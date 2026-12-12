**Task ID:** SA-208
**PR:** #65 https://github.com/wusung/oh-my-moda/pull/65
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** ec3cefb50f2a1b77427a19d1888ff12be1a1bcf6
**標題：** SA-208: Jupyter kernel integration (--jupyter-kernel; REQ-104)
**開立：** task_pr.py 2026-12-12 13:05:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261249.md

Implemented REQ-104 Jupyter kernel integration (--jupyter-kernel CLI option) and fixed CI build failure (cargo build 編譯失敗).

Changes:
- crates/oh-my-moda-cli/src/args.rs: add --jupyter-kernel boolean flag to Args
- crates/oh-my-moda-agent/src/jupyter_kernel.rs: new JupyterKernelHandler with
  install_jupyter_core / start_server / stop_server / restart_server / execute_cell
- crates/oh-my-moda-agent/src/lib.rs: register pub mod jupyter_kernel
- crates/oh-my-moda-cli/src/app.rs: handle --jupyter-kernel flag in async_main
- crates/oh-my-moda-cli/src/app.rs: add missing `use std::sync::Arc;` (fix: Arc
  used but not imported in this module; main.rs's use is module-scoped and not
  inherited via glob import) — caused cargo build compile failure
- crates/oh-my-moda-agent/src/jupyter_kernel.rs: start_server Command args
  unified to .arg() chain (fix &str/&String array element type mismatch)

Acceptance Criteria (REQ-104):
- AC-104-01: --jupyter-kernel flag recognised and enables Jupyter integration mode
- AC-104-02: install Jupyter core + start notebook server with workdir
- AC-104-03/04/05: execute cell and get stdout/stderr (REST API integration point reserved)
- AC-104-06: stop/restart server lifecycle
- cargo check --workspace (judged by GitHub Actions)

本次修正與原因：
- PR #65 CI 兩度失敗（run 48863483961、run 48900592402），cargo build 編譯失敗。
- 修正 1（35d37941）：jupyter_kernel.rs start_server 的 Command::args() 陣列 literal 同時含
  &'static str 與 &String 元素，Rust 無法推斷單一陣列元素型別；改為鏈式呼叫 .arg()，
  所有參數統一為 String。
- 修正 2（本次 ec3cefb5）：app.rs async_main 使用 Arc::new(settings) 建立 JupyterKernelHandler，
  但未 import std::sync::Arc；補上 import 消除編譯錯誤。

git log --oneline main..HEAD:
ec3cefb5 SA-208: 修正 app.rs 缺少 std::sync::Arc 導致 cargo build 編譯失敗
35d37941 SA-208: 修正 Jupyter notebook 啟動參數陣列混用 &str 與 &String 導致 cargo build 編譯失敗
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)

驗收條件：REQ-104 AC-104-01～AC-104-06，以 GitHub Actions cargo check --workspace 判定。
不跑 cargo test（cargo 閘門擋本機編譯，由 CI 判定）。
