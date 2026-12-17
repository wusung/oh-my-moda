**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** f6949fc4ae2c77e309a88cb8f5d6b7b2f077c9f2
**標題：** SA-102: 實作 install [target] 子命令（REQ-102）
**開立：** task_pr.py 2026-12-17 21:29:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621/oh-my-moda
本次修正與原因：
- PR #281 review agent FAIL（handoff/SA-102-verify-fail.md）。退回原因：首次安裝會失敗，atomic_replace_with_backup（install.rs:265）未檢查現行執行檔是否存在，直接 fs::rename(exe, prev) 更名為 `.prev` 備份；不存在時（新安裝）回傳 Io 錯誤並中斷安裝，違反 REQ-102「安裝或更新」及 AC-102-01/02/03。
- 修正：atomic_replace_with_backup 先判斷現行執行檔是否存在，不存在則略過備份，直接將暫存檔更名為現行執行檔；替換失敗時仍嘗試將 `.prev` 還原為現行執行檔。在 crates/oh-my-moda-cli/src/commands/install/tests.rs 補上「缺少現行執行檔時略過備份」與「現行執行檔存在時備份並替換」兩項純本機測試；寫入 docs/notes/swe/SA-102.md 回饋筆記，與修正同一個 commit f6949fc4。
- 只修本任務的問題；module_lint 僅回報既有 args.rs:803（未列入 baseline，未由本任務動過，未在此修正；CI 仍為最終判定）。
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621 log --oneline main..HEAD：
f6949fc4 SA-102: 修正 install 首次安裝失敗（atomic_replace_with_backup 缺少現行執行檔存在性檢查）
f0dd4732 SA-102: 實作 install [target] 子命令（REQ-102）
驗收條件（REQ-102 AC-102-01～04）：
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。
