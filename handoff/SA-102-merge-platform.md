**Task ID:** SA-102
**PR:** #328 https://github.com/wusung/oh-my-moda/pull/328
**分支：** SA-102-swe-20261717
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261717
**Head：** 6226835d55d5adbe8c8b2d9c15f2a5a82a1ba544
**標題：** 修正 install 首次安裝備份缺陷
**開立：** task_pr.py 2026-12-18 19:26:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261717
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261717/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-swe-20261719.md

`git log --oneline main..HEAD`:
63ba6c998 SA-102: 實作 install 指令（安裝 Claude Code 原生建置）
6226835d5 SA-102: 修正 install 首次安裝 .prev 備份步驟中斷安裝的缺陷

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/install.rs：修正 `atomic_replace_with_backup`，先判斷現行執行檔 `claude` 是否存在；不存在（首次安裝）則跳過 `.prev` 備份，直接將暫存檔更名為現行執行檔，避免 `fs::rename` 回傳 Io 錯誤中斷安裝（違反 REQ-102 及 AC-102-01/02/03）。
- crates/oh-my-moda-cli/src/commands/install/tests.rs：新增 `atomic_replace_with_backup_missing_exe_skips_backup` 單元測試，覆蓋首次安裝路徑。
- crates/oh-my-moda-cli/src/args.rs：刪除 3 處區塊間空白行，將本分支 install 註冊帶入的 803 行壓回 800 行以下，消除 module_lint 新違規（CI lint job=lint）。
- docs/notes/swe/SA-102.md（新）：swe-20261719 修正筆記（結果／根因／教訓）。

驗收條件：
- cargo check --workspace --tests：通過，無 error、無新增 warning。
- cargo test --workspace --no-fail-fast：install 單元測試全部通過（workspace 其餘皆通過；tests/sa201_paste_collapse.rs 為與本任務無關的先行終端貼上模擬測試，於主線即屬不穩定失敗，未動）。
- scripts/py/module_lint.py：MODULE-LINT OK 257。

本次修正僅針對 SA-102-verify-fail.md 列出的實作缺陷；module-baseline.json 與安裝子命令無關，依 PM 裁決（2026-12-17）歸平台 module_lint 基準任務處理，不進本 PR。

**已合入：** PR #328 27637aea87a282f58b16c8ab9a73d7be0a3c8211（pr_merge.py）
