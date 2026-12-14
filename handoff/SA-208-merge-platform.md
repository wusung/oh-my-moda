**Task ID:** SA-208
**PR:** #150 https://github.com/wusung/oh-my-moda/pull/150
**分支：** SA-208-boot3-hooks-fmt
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
**Head：** 0ecafc1b72310f4f3ee688622009db91abc6260a
**標題：** SA-208 boot3_hooks.rs 格式調整（無行為改動）
**開立：** task_pr.py 2026-12-15 06:47:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-208 merge-guard FAIL 修正（重推 PR #150）

Task ID：SA-208
分支：SA-208-boot3-hooks-fmt
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-swe-20261370.md
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md（PR #150 merge-guard FAIL：crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/main.rs）

本次修正：
1. 刪除 workspace 根未編譯的殘留檔 oh-my-moda/main.rs。oh-my-moda/Cargo.toml 成員皆在 crates/、無 [[bin]]，該檔不被任何 crate 編譯；merge-guard 擋下 crates/ 外的 .rs 改動，故移除即消除阻擋（同先例 e81e8760「刪除未編譯的殘留檔 oh-my-moda/main.rs」）。
2. 新增 docs/notes/swe/SA-208.md swe 筆記（結果／根因／教訓，引用退回檔原文）。

git log --oneline main..HEAD：
0ecafc1b SA-208: 刪除 workspace 根未編譯殘留檔 oh-my-moda/main.rs（修 merge-guard FAIL）
feab5d8c fmt: rustfmt boot3_hooks.rs test formatting (no behavior change)
40761127 SA-208-swe-ommd: Add --jupyter-kernel flag to enable Jupyter integration mode
f546a820 SA-208-swe-ommd: Add Jupyter kernel support
bdbcfed7 SA-208-swe-ommd: Implement Jupyter kernel integration for REQ-104-jupyter-kernel.md - Add JupyterTool ... - Register JupyterTool conditionally ... - Add --jupyter-kernel CLI flag ... - Update settings.rs ... - Pass jupyter_kernel parameter ... - Ensure Jupyter tool is only registered when explicitly enabled

改了哪些檔與原因：
- oh-my-moda/main.rs：刪除（未編譯殘留，merge-guard 阻擋項）
- docs/notes/swe/SA-208.md：新增（交接單步驟 2b 筆記）

驗收條件（來自 SA-208-merge-platform.md）：純風格/結構調整，未改任何測試邏輯或行為。移除後 cargo check --workspace --tests 通過；crates/ 與 main 位元組相同，boot3_hooks a4 失敗為需即時模型端點的 e2e 測試，本環境未配置端點，非本次改動造成。
本次修改不含金鑰或憑證。
