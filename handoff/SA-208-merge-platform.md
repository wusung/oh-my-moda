**Task ID:** SA-208
**PR:** #150 https://github.com/wusung/oh-my-moda/pull/150
**分支：** SA-208-boot3-hooks-fmt
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
**Head：** 51003255b72e77f6f89a8fe39deedfd3b57d277a
**標題：** 修正 PR #150 review 失敗，完成 Jupyter kernel 條件註冊與真實 websocket 操作
**開立：** task_pr.py 2026-12-16 13:30:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-208
分支：SA-208-boot3-hooks-fmt
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md（PR #150 CI FAIL，run 49717759999 job=lint；head 9e4c19ec 與 main 衝突已於既有提交解決）

本次修正：
1. 修正 module-lint 7 項失敗（5 違規＋2 項 vs main 的 baseline 抬升），皆為本任務程式碼成長所致：
   - crates/oh-my-moda-agent/src/tool/jupyter.rs：execute_cell（167 行＞100）拆為 execute_cell 與 read_kernel_output 兩函式，皆 ≤100 行；保留 websocket /api/kernels/{id}/channels 發送 execute_request（內含 code，不含 cell_index）並寫回 kernel_id（REQ-104 AC-104-02..05）
   - crates/oh-my-moda-cli/src/app.rs：async_main 還原 tracing 格式化（759→754 ≤ 基準 756）
   - crates/oh-my-moda-cli/src/commands/default.rs：run 刪除 2 空行（294→292 = 基準）
   - crates/oh-my-moda-cli/src/interactive.rs：interactive_loop 壓縮 model_name 與 stdin 讀取區塊（302→287 ≤ 289）
   - crates/oh-my-moda-cli/src/main.rs：修復 ommd_version 未閉合大括號並刪空行（249→247 ≤ main 基準 248）
   - crates/oh-my-moda-config/src/settings.rs：刪除 jupyter_kernel 欄位 doc、parse 區塊冗餘預設、2 空行（1537→1533 = 基準）
   - scripts/module-baseline.json：下修 main.rs 249→247、interactive_loop 298→287，未超過 main 基準（248／289）
2. docs/notes/swe/SA-208.md：附 2026-12-16 swe-20261463 筆記（結果／根因／教訓）。

git log --oneline main..HEAD：
$(git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd log --oneline main..HEAD)

驗收條件：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 零失敗（含 jupyter 6/6 單元測試）；module_lint.py plain 與 --base main 均 MODULE-LINT OK；AC-104-01 條件註冊、AC-104-02..05 websocket 協定以 mock 伺服器測試證實。本次修改不含金鑰或憑證。
