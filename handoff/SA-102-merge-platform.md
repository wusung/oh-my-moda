**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** 67b189c830b06a07dfd990f6789598adf87f45df
**標題：** 移除 module-baseline.json（歸屬平台 module_lint 基準任務），補 swe-20261643 筆記
**開立：** task_pr.py 2026-12-18 00:05:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-swe-20261646.md

本次修正與原因:
- 本輪無程式碼變更。既有 HEAD 已含 `install.rs:265` `atomic_replace_with_backup` 現行執行檔存在性檢查（f6949fc4，新安裝略過備份）與 args.rs 800 行上限（34258d01）；`scripts/module-baseline.json` 已依 PM 裁決（2026-12-17 23:16，REQ-102 方案 (a)）從分支移除（731e5ba21），由平台 module_lint 基準任務另行處理。
- 退回項目（handoff/SA-102-verify-fail.md）：「fs::rename(exe, prev) 更名為 `.prev` 備份；不存在時（新安裝）回傳 Io 錯誤並中斷安裝，違反 REQ-102 及 AC-102-01/02/03」——已由 f6949fc4 先判斷 `exe.exists()`，不存在則跳過備份；「CI FAIL job=lint」（args.rs 803 > 800 新違規）——已由 34258d01 壓回 800 行。

本機驗證（2026-12-18 swe-20261646）:
- `module_lint --base origin/main`：MODULE-LINT OK 228。
- `cargo check --workspace --tests`：exit 0（僅預先存在測試檔 unused import 警告，無錯誤）。
- `cargo test --workspace --no-fail-fast`：全區並行時 d018_input_echo、d023_interactive_tool_rendering、sa201_paste_collapse 標記失敗（PTY 互斥／資源競爭，與 SA-102 install 子命令無關；單獨執行皆通過）。其餘全綠。CI 仍為最終判定。

驗收條件（REQ-102 AC-102-01～04）:
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621 log --oneline main..HEAD:
67b189c83 SA-102: 本輪確認無新違規，補 swe-20261646 筆記
731e5ba21 SA-102: 移除 module-baseline.json（歸屬平台 module_lint 基準任務，不併入 PR #281），補 swe-20261643 筆記
7fffe4166 SA-102: 本機 check/module_lint 通過，補 swe-20261638 筆記並準備重推 SA-102
0ee591930 SA-102: 本機驗證全通過（module_lint/cargo check/cargo test），補 swe-20261635 筆記
34258d01c SA-102: 修正 CI module_lint 失敗（args.rs 超過 800 行上限）
f6949fc4a SA-102: 修正 install 首次安裝失敗（atomic_replace_with_backup 缺少現行執行檔存在性檢查）
f0dd4732a SA-102: 實作 install [target] 子命令（REQ-102）
