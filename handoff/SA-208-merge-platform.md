**Task ID:** SA-208
**PR:** #150 https://github.com/wusung/oh-my-moda/pull/150
**分支：** SA-208-boot3-hooks-fmt
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
**Head：** 9e4c19ec00fe6a0f058aa71f692639106a091ad1
**標題：** 修正 PR #150 review 失敗，完成 Jupyter kernel 條件註冊與真實 websocket 操作
**開立：** task_pr.py 2026-12-16 12:22:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-208
分支：SA-208-boot3-hooks-fmt
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md（PR #150：與 main 衝突；merge-guard FAIL 與 review agent FAIL 已於既有提交修正）

本次修正：
1. `git merge main`（不 rebase）解決 PR #150 分支與 main 的合併衝突；31 個衝突集中於 handoff/ 與 docs/ 等非 SA-208 程式檔，已採 main 版本同步。SA-208 程式碼無行為變更：--jupyter-kernel 寫回 settings.jupyter_kernel（app.rs/interactive.rs/default.rs）、JupyterTool 條件註冊並經 websocket /api/kernels/{id}/channels 執行 execute_request（內含 code，不含 cell_index）、執行後寫回 kernel_id 皆已就緒。
2. docs/notes/swe/SA-208.md 附記 2026-12-16 swe-20261455 結果／根因／教訓。

git log --oneline main..HEAD：
9e4c19e SA-208: 合併 main 並解決 PR #150 與 main 衝突，保留 Jupyter kernel 條件註冊與真實 websocket 操作
0b2c839 SA-208: 修正 PR #150 退回，僅保留 Jupyter kernel 條件註冊與 jupyter_kernel 寫回
1345c17 SA-208: 合並 main 並解決 agent.rs / tool/mod.rs import 衝突
7c975bc SA-208: 修正 PR #150 review 失敗，完成 Jupyter kernel 條件註冊與真實 websocket 操作
0ddf716 SA-208: 合入 main 並解決 PR #150 分支衝突，保留 --jupyter-kernel 與 Jupyter kernel 整合
0ecafc1 SA-208: 刪除 workspace 根未編譯殘留檔 oh-my-moda/main.rs（修 merge-guard FAIL）
feab5d8 fmt: rustfmt boot3_hooks.rs test formatting (no behavior change)
4076112 SA-208-swe-ommd: Add --jupyter-kernel flag to enable Jupyter integration mode
f546a82 SA-208-swe-ommd: Add Jupyter kernel support
bdbcfed SA-208-swe-ommd: Implement Jupyter kernel integration for REQ-104-jupyter-kernel.md

驗收條件：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 零失敗（含 jupyter 6/6 單元測試、d018 4/4 TTY 測試）；AC-104-01 條件註冊已滿足；AC-104-02..05 以 mock 伺服器測試證實。本次修改不含金鑰或憑證。
