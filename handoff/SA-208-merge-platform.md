**Task ID:** SA-208
**PR:** #150 https://github.com/wusung/oh-my-moda/pull/150
**分支：** SA-208-boot3-hooks-fmt
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
**Head：** 0ddf716690f29ddc52ea0e797c48cde208ca6050
**標題：** SA-208 boot3_hooks.rs 格式調整（無行為改動）
**開立：** task_pr.py 2026-12-15 07:13:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-208
分支：SA-208-boot3-hooks-fmt
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261373.md
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md（PR #150 與 main 衝突；原 head 0ecafc1b）

本次修正：
1. 在 worktree 執行 `git merge main`，解決五個檔案的合併衝突（agent.rs、tool/mod.rs、settings.rs、main.rs、boot3_hooks.rs）；main.rs 歸一為 main 版模組化入口。
2. 保留 --jupyter-kernel：args.rs 新增旗標欄位，app.rs 在 load_settings 後寫入 settings.jupyter_kernel，agent.rs 視設定條件註冊 JupyterTool；tool/mod.rs 與 settings.rs 合入相應模組與欄位（REQ-104）。
3. boot3_hooks.rs 掛鉤命令改為 POSIX 語法（避免 /bin/sh=dash 的 here-string 誤判，a4 測試）。
4. 補寫 docs/notes/swe/SA-208.md swe 筆記（結果／根因／教訓，引用退回檔）。

git log --oneline main..HEAD：
0ddf7166 SA-208: 合入 main 並解決 PR #150 分支衝突，保留 --jupyter-kernel 與 Jupyter kernel 整合
0ecafc1b SA-208: 刪除 workspace 根未編譯殘留檔 oh-my-moda/main.rs（修 merge-guard FAIL）
feab5d8c fmt: rustfmt boot3_hooks.rs test formatting (no behavior change)
40761127 SA-208-swe-ommd: Add --jupyter-kernel flag to enable Jupyter integration mode
f546a820 SA-208-swe-ommd: Add Jupyter kernel support
bdbcfed7 SA-208-swe-ommd: Implement Jupyter kernel integration for REQ-104-jupyter-kernel.md（JupyterTool、--jupyter-kernel、settings jupyter_kernel）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/agent.rs：工具註冊改為設定驅動，--jupyter-kernel 開啟時條件註冊 JupyterTool（REQ-104）。
- crates/oh-my-moda-agent/src/tool/mod.rs：增 jupyter、enter_plan_mode、exit_plan_mode 模組與匯出。
- crates/oh-my-moda-config/src/settings.rs：新增 jupyter_kernel／allowed_tools／disallowed_tools／閘門欄位。
- crates/oh-my-moda-cli/src/main.rs：歸一為 main 版模組化分派入口（解與 main 衝突）。
- crates/oh-my-moda-cli/src/args.rs：新增 --jupyter-kernel 旗標。
- crates/oh-my-moda-cli/src/app.rs：load_settings 後寫入 settings.jupyter_kernel。
- crates/oh-my-moda-cli/tests/boot3_hooks.rs：掛鉤命令改 POSIX 語法。
- docs/notes/swe/SA-208.md：新增本輪筆記。

驗收條件：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 通過；merge-guard 不擋 crates/ 外的 .rs（工作區根 oh-my-moda/main.rs 已刪除）。純結構合併修正，未改測試邏輯或行為。
本次修改不含金鑰或憑證。
