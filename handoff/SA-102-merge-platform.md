**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** 7fffe41660409ab296b6162a74db85e00b916ef4
**標題：** 本機 check/module_lint 通過，補 swe-20261638 筆記並重推 SA-102
**開立：** task_pr.py 2026-12-17 23:04:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-swe-20261638.md

本次修正與原因:
- 僅補交接單要求的 swe-20261638 筆記（docs/notes/swe/SA-102.md 新增 `## 2026-12-17 swe-20261638`：結果／根因／教訓）。程式碼修正（install.rs atomic_replace_with_backup 現行執行檔存在性檢查 f6949fc4；args.rs 由 803 行壓回 800 行 f34258d01）已於既有 commit 併入本分支，本次無新的程式碼變更。
- 本機驗證：module_lint --base origin/main 回報 `MODULE-LINT OK 228`；`cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 僅 sa201_paste_collapse 目標在全區並行時標記失敗（單獨執行 4 passed，與 SA-102 程式碼無關，非本任務範圍）。clippy 本地被 cargo-gate 攔截，以 CI 作最終判定。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621 log --oneline main..HEAD:
7fffe416 SA-102: 本機 check/module_lint 通過，補 swe-20261638 筆記並準備重推 SA-102
0ee59193 SA-102: 本機驗證全通過（module_lint/cargo check/cargo test），補 swe-20261635 筆記
34258d01 SA-102: 修正 CI module_lint 失敗（args.rs 超過 800 行上限）
f6949fc4 SA-102: 修正 install 首次安裝失敗（atomic_replace_with_backup 缺少現行執行檔存在性檢查）
f0dd4732 SA-102: 實作 install [target] 子命令（REQ-102）

驗收條件（REQ-102 AC-102-01～04）:
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。
