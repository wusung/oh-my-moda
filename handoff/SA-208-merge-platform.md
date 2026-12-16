**Task ID:** SA-208
**PR:** #150 https://github.com/wusung/oh-my-moda/pull/150
**分支：** SA-208-boot3-hooks-fmt
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
**Head：** a3b4ca8662c795efb508deb1b37736a98225278b
**標題：** 修正 PR #150 CI lint 失敗，同步 main 並下修 module baseline
**開立：** task_pr.py 2026-12-16 13:49:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-208
分支：SA-208-boot3-hooks-fmt
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md（PR #150 CI FAIL，run 49717759999 job=lint；head 9e4c19ec 與 main 衝突）

本次修正：
1. `git merge main` 將分支同步至 main（03000647），解決 interactive.rs 與 scripts/module-baseline.json 合并衝突（兩檔皆採本分支版本，使程式碼自洽並通過編譯）；不 rebase、不 force。
2. module-lint：main.rs 248→247 行（刪 1 空行，≤ 基準 247）；app.rs::async_main 756→754 行已寫入基準（scripts/module-baseline.json --write-baseline 下修，未調高任何項目）；plain 與 --base main 均 MODULE-LINT OK。
3. docs/notes/swe/SA-208.md：附 2026-12-16 swe-20261465 筆記（結果／根因／教訓，引用 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md 原文）。

git log --oneline main..HEAD：
a3b4ca86 SA-208: 縮回 module baseline 與 main.rs 行數，附 2026-12-16 swe-20261465 筆記
40aacb40 Merge main into SA-208-boot3-hooks-fmt
51003255 SA-208: 修正 PR #150 CI lint 失敗，將 jupyter execute_cell 拆為兩個 ≤100 行函式並縮回 baseline
9e4c19ec SA-208: 合併 main 並解決 PR #150 與 main 衝突，保留 Jupyter kernel 條件註冊與真實 websocket 操作
0b2c8394 SA-208: 修正 PR #150 退回，僅保留 Jupyter kernel 條件註冊與 jupyter_kernel 寫回
1345c171 SA-208: 合並 main 並解決 agent.rs / tool/mod.rs import 衝突
7c975bc0 SA-208: 修正 PR #150 review 失敗，完成 Jupyter kernel 條件註冊與真實 websocket 操作
0ddf7166 SA-208: 合入 main 並解決 PR #150 分支衝突，保留 --jupyter-kernel 與 Jupyter kernel 整合
0ecafc1b SA-208: 刪除 workspace 根未編譯殘留檔 oh-my-moda/main.rs（修 merge-guard FAIL）
feab5d8c fmt: rustfmt boot3_hooks.rs test formatting (no behavior change)
40761127 SA-208-swe-ommd: Add --jupyter-kernel flag to enable Jupyter integration mode
f546a820 SA-208-swe-ommd: Add Jupyter kernel support
bdbcfed7 SA-208-swe-ommd: Implement Jupyter kernel integration for REQ-104-jupyter-kernel.md - Add JupyterTool for Jupyter kernel operations (install, start, execute, shutdown) - Register JupyterTool conditionally based on jupyter_kernel setting - Add --jupyter-kernel CLI flag to enable Jupyter integration - Update settings.rs to include jupyter_kernel field - Pass jupyter_kernel parameter through settings loading chain - Ensure Jupyter tool is only registered when explicitly enabled

驗收條件：
- cargo check --workspace --tests：通過。
- module_lint.py 及 module_lint.py --base main：MODULE-LINT OK。
- cargo test --workspace --no-fail-fast：jupyter 6/6 單元測試通過；唯有 4 項失敗為 main 併入的 sa201_paste_collapse（SA-201 的 paste 渲染測試，未觸及其程式碼，不屬 SA-208 範圍，未修；歸 SA-201 主線修正後再驗，在 PR 說明註明未做原因）。
- AC-104-01 條件註冊、AC-104-02..05 websocket 協定：沿用既有 jupyter 6/6 單元測試與 mock 伺服器驗證。
- 本次修改不含金鑰或憑證。
