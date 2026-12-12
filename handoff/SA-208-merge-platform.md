**Task ID:** SA-208
**PR:** #81 https://github.com/wusung/oh-my-moda/pull/81
**分支：** SA-208-swe-20261265
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265
**Head：** 4daab805d7c962e8d9c5809404b7ed32b8524dde
**標題：** SA-208 實作 REQ-104 Jupyter Kernel 整合並新增 --jupyter-kernel 選項
**開立：** task_pr.py 2026-12-12 21:05:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-208
**分支:** SA-208-swe-20261265
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-20261265/oh-my-moda
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261265.md
**git log --oneline main..HEAD:**
4daab805 SA-208: 實作 REQ-104 Jupyter Kernel 整合並新增 --jupyter-kernel 選項

**改了哪些檔與原因：**
- 新增 oh-my-moda/crates/oh-my-moda-agent/src/jupyter.rs：實作 JupyterKernel 生命週期（安裝核心環境、啟動 notebook 伺服器、建立工作階段、執行單元格、取得輸出、關閉伺服器），對應 REQ-104 FR-104-02/03/04/05。
- 修改 oh-my-moda/crates/oh-my-moda-agent/src/lib.rs：宣告 `pub mod jupyter;`，將 Jupyter 模組納入 agent crate。
- 修改 oh-my-moda/crates/oh-my-moda-cli/src/args.rs：新增 `--jupyter-kernel` 旗標（REQ-104 / FR-104-01）。
- 修改 oh-my-moda/crates/oh-my-moda-cli/src/app.rs：在啟動流程中接入 `--jupyter-kernel`，執行核心安裝並啟動 Jupyter 伺服器。

**驗收條件：**
- worktree 從 main 開（分支 SA-208-swe-20261265）：是
- 已 commit 且訊息含 SA-208：是（4daab805）
- task_pr.py open SA-208 已執行，推分支、開 task PR、寫 PR 紀錄 handoff/SA-208-merge-platform.md：本次執行
- 未本機編譯：是（build／test 由 GitHub Actions 判定）
- 未寫 QA／測試報告：是
- 未合併：是
- 未移除 worktree：是
