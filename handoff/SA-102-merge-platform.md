**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** 731e5ba216aeead269c2a6c4b8030e68032e4398
**標題：** 移除 module-baseline.json（歸屬平台 module_lint 基準任務），補 swe-20261643 筆記
**開立：** task_pr.py 2026-12-17 23:27:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-swe-20261643.md

本次修正與原因:
- PM 裁決（2026-12-17 23:16，REQ-102 方案 (a)）：`oh-my-moda/scripts/module-baseline.json`（43 行）未於任務說明、提交訊息與驗收條件中提及，與 REQ-102 install 安裝子命令無關，移出 PR #281，由平台 module_lint 基準任務另行處理；故從本分支移除該新檔（此 commit 僅刪除該檔並補筆記，未改任何 Rust 原始碼）。
- `install.rs:265` `atomic_replace_with_backup` 現行執行檔存在性檢查（f6949fc4）與 args.rs 800 行上限（34258d01）已併入既有 HEAD，本輪不再變更程式碼。
- 筆記：docs/notes/swe/SA-102.md 新增 `## 2026-12-17 swe-20261643`（結果／根因／教訓，引用 handoff/SA-102-verify-fail.md 原文）。

**純文件：** 是

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621 log --oneline main..HEAD:
731e5ba21 SA-102: 移除 module-baseline.json（歸屬平台 module_lint 基準任務，不併入 PR #281），補 swe-20261643 筆記
7fffe4166 SA-102: 本機 check/module_lint 通過，補 swe-20261638 筆記並準備重推 SA-102
0ee591930 SA-102: 本機驗證全通過（module_lint/cargo check/cargo test），補 swe-20261635 筆記
34258d01c SA-102: 修正 CI module_lint 失敗（args.rs 超過 800 行上限）
f6949fc4a SA-102: 修正 install 首次安裝失敗（atomic_replace_with_backup 缺少現行執行檔存在性檢查）
f0dd4732a SA-102: 實作 install [target] 子命令（REQ-102）

驗收條件（REQ-102 AC-102-01～04）:
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。

本機驗證：
- `cargo check --workspace --tests`：exit 0。
- `module_lint --base origin/main`：MODULE-LINT OK 228。
- `cargo test --workspace --no-fail-fast`：全區並行時 d018_input_echo 標記失敗（PTY 互斥，與 SA-102 無關；單獨執行 4 passed），其餘全綠。CI 仍為最終判定。
