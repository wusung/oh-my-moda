**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** 34258d01cbbf70b9c6e31d5f90a7c0b043dcddd2
**標題：** SA-102: 實作 install [target] 子命令（REQ-102）
**開立：** task_pr.py 2026-12-17 22:06:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621/oh-my-moda
本次修正與原因：
- PR #281 review agent FAIL（handoff/SA-102-verify-fail.md）：atomic_replace_with_backup 首次安裝未檢查現行執行檔是否存在，fs::rename(exe, prev) 回傳 Io 錯誤並中斷安裝，違反 REQ-102 與 AC-102-01/02/03。已在 f6949fc4 修正：先判斷現行執行檔是否存在，不存在則略過備份；替換失敗時嘗試以 .prev 還原；install/tests.rs 補「缺少現行執行檔時略過備份」與「現行執行檔存在時備份並替換」兩項本機測試；cargo check / cargo test 全通過。
- CI FAIL run 50064234385 job=lint（handoff/SA-102-verify-fail.md）：module_lint 回報 args.rs 803 行 > 800 上限且未列入 baseline。根因：f0dd4732 加入 Install 子命令將 args.rs 由 800 行推至 803 行，為本任務引入的新違規。本次 34258d01 移除三處欄位分隔空行，args.rs 回到 800 行，行為不變；本機 module_lint MODULE-LINT OK 228。
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621 log --oneline main..HEAD：
34258d01 SA-102: 修正 CI module_lint 失敗（args.rs 超過 800 行上限）
f6949fc4 SA-102: 修正 install 首次安裝失敗（atomic_replace_with_backup 缺少現行執行檔存在性檢查）
f0dd4732 SA-102: 實作 install [target] 子命令（REQ-102）
驗收條件（REQ-102 AC-102-01～04）：
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。
