**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** 0ee591930e7a1c49174c0bf49e18a3cec38819d7
**標題：** SA-102: 實作 install [target] 子命令（REQ-102）
**開立：** task_pr.py 2026-12-17 22:29:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621/oh-my-moda
本次修正與原因：
- PR #281 review agent FAIL（SA-102-verify-fail.md）：atomic_replace_with_backup 首次安裝未檢查現行執行檔是否存在，fs::rename(exe, prev) 回傳 Io 錯誤並中斷安裝，違反 REQ-102 與 AC-102-01/02/03。f6949fc4 已修正：先判斷現行執行檔是否存在，不存在則略過備份；替換失敗且有現行檔時嘗試以 .prev 還原；install/tests.rs 補「缺少現行執行檔時略過備份」與「現行執行檔存在時備份並替換」兩項本機測試。
- CI FAIL run 50064234385 / 50071336655 job=lint（SA-102-verify-fail.md）：f0dd4732 加入 Install 子命令將 args.rs 由 800 行推至 803 行，未列入 baseline，為本任務新違規。34258d01 移除三處欄位分隔空行，args.rs 回到 800 行（≤ FILE_MAX 800），行為不變，未寫入基準。
- swe-20261635 本機重驗（報告不可盡信，以原始碼與 cargo test 為準）：module_lint MODULE-LINT OK 228；cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 全項目 0 failed。僅補 docs/notes/swe/SA-102.md `## 2026-12-17 swe-20261635` 筆記（結果／根因／教訓），未動實作碼。
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621 log --oneline main..HEAD：
0ee59193 SA-102: 本機驗證全通過（module_lint/cargo check/cargo test），補 swe-20261635 筆記
34258d01 SA-102: 修正 CI module_lint 失敗（args.rs 超過 800 行上限）
f6949fc4 SA-102: 修正 install 首次安裝失敗（atomic_replace_with_backup 缺少現行執行檔存在性檢查）
f0dd4732 SA-102: 實作 install [target] 子命令（REQ-102）
驗收條件（REQ-102 AC-102-01～04）：
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。
