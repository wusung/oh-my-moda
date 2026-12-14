**Task ID:** SA-065
**PR:** #143 https://github.com/wusung/oh-my-moda/pull/143
**分支：** SA-065-swe-20261356
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-065-swe-20261356
**Head：** cb18350a20bb475dd2f676425525a87347407c91
**標題：** [SA-065] 實作 ommd doctor 子命令（REQ-065 安裝健康診斷報告）
**開立：** task_pr.py 2026-12-15 04:49:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-065
**分支：** SA-065-swe-20261356
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-065-swe-20261356/oh-my-moda
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-065-swe-20261356.md
**git log main..HEAD：**
cb18350a SA-065: 實作 ommd doctor 子命令（REQ-065 安裝健康診斷報告）

**改了哪些檔與原因：**
- crates/oh-my-moda-cli/src/commands/doctor.rs：新增 `ommd doctor` 子命令實作（REQ-065），輸出安裝健康診斷報告
- crates/oh-my-moda-cli/src/commands/doctor/tests.rs：doctor 子命令單元測試
- crates/oh-my-moda-cli/tests/doctor.rs：doctor 子命令整合測試（assert_cmd 對實際 ommd doctor 二進位）
- crates/oh-my-moda-cli/src/commands/mod.rs：註冊 `pub(crate) mod doctor;`
- crates/oh-my-moda-cli/src/args.rs：新增 `Commands::Doctor` 子命令變體
- crates/oh-my-moda-cli/src/app.rs：分派 `Commands::Doctor` 到 `commands::doctor::run()`
- crates/oh-my-moda-cli/src/main.rs：`mod remote_control;` 改為 `pub(crate) mod remote_control;`，供 doctor.rs 呼叫 `load_authorized_keys()`

**驗收條件：**
- FR-065-01：接受 `ommd doctor` 命令，輸出安裝健康狀態報告
- FR-065-02：報告包含版本、提交 hash、平台、安裝路徑、設定安裝方式
- FR-065-03：檢查搜尋功能、自動更新狀態、API 連線可用性
- FR-065-04：檢查遠端控制狀態（連線、訂閱驗證、功能旗標、Remote Control 可用性）
- FR-065-05：檢查組織政策與訂閱驗證狀態
- FR-065-06：尊重 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`，禁用非必要流量測試
- NFR-065-01：診斷報告生成時間不超過 5 秒
- NFR-065-02：報告輸出格式一致，易於解析與閱讀

**驗證結果：**
- `cargo test --workspace --no-fail-fast`：57 個測試組，0 失敗（doctor 單元測試 4 通過，整合測試 4 通過）
- `cargo check -p oh-my-moda-cli`：乾淨
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK，exit 0

**已合入：** PR #143 62fae8c4305385e5ceb68adaef2268f9de0ba3e1（pr_merge.py）
