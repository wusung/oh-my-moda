**Task ID:** SA-208
**PR:** #65 https://github.com/wusung/oh-my-moda/pull/65
**分支：** SA-208-swe-20261249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
**Head：** 3d8cb8e32bb90c9f9aab3f17c3d63f2b09bb57ed
**標題：** SA-208: Jupyter kernel integration (--jupyter-kernel; REQ-104)
**開立：** task_pr.py 2026-12-12 03:56:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-208
分支: SA-208-swe-20261249
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261249
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261249.md

Implemented REQ-104 Jupyter kernel integration (--jupyter-kernel CLI option).

Changes:
- crates/oh-my-moda-cli/src/args.rs: add --jupyter-kernel boolean flag to Args
- crates/oh-my-moda-agent/src/jupyter_kernel.rs: new JupyterKernelHandler with
  install_jupyter_core / start_server / stop_server / restart_server / execute_cell
- crates/oh-my-moda-agent/src/lib.rs: register pub mod jupyter_kernel
- crates/oh-my-moda-cli/src/app.rs: handle --jupyter-kernel flag in async_main

Acceptance Criteria (REQ-104):
- AC-104-01: --jupyter-kernel flag recognised and enables Jupyter integration mode
- AC-104-02: install Jupyter core + start notebook server with workdir
- AC-104-03/04/05: execute cell and get stdout/stderr (REST API integration point reserved)
- AC-104-06: stop/restart server lifecycle
- cargo check --workspace (judged by GitHub Actions)

Head: 3d8cb8e3
git log --oneline main..HEAD:
3d8cb8e3 SA-208: Implement --jupyter-kernel CLI option with Jupyter kernel lifecycle management (REQ-104)
