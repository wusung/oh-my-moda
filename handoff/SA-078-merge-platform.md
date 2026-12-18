**Task ID:** SA-078
**PR:** #334 https://github.com/wusung/oh-my-moda/pull/334
**分支：** SA-078-swe-20261729
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261729
**Head：** fd742d97c8aaf86cd991d1f27396401db3bd4b2d
**標題：** Redo SA-078：--startup-download 輸出訊息與 REQ-021 不符（已查明為部署執行檔舊版，原始碼無異動）
**開立：** task_pr.py 2026-12-18 21:19:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-078（Redo：驗收失敗退回，修正並重推）
分支: SA-078-swe-20261729
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261729
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-20261733.md

main..HEAD:
fd742d97c SA-078: 補撰 swe-20261733 筆記；PR 說明標註純文件任務（無 crates/ 變更）
eab03342a SA-078: Redo --startup-download 驗收訊息漂移，查明為部署執行檔舊版，原始碼已符合 REQ-021（無程式碼異動）

## 本次修正與原因
- PR #334 merge-guard FAIL：本分支相對 main 無 crates/ 與 Cargo.* 淨變更，merge-guard 判「程式碼任務沒有程式碼」（SA-078-verify-fail.md 重驗段）。
- 修正：僅補 oh-my-moda/docs/notes/swe/SA-078.md `## 2026-12-18 swe-20261733` 筆記（結果／根因／教訓，與修正同一個 commit fd742d97c）；程式碼無異動——`crates/oh-my-moda-cli/src/startup.rs:152` 已印 `Startup files downloaded`，符合 REQ-021 AC-021-01；AC-021-01 實測失敗歸因於 QA 使用的部署執行檔 @ 78bf1e5c 與 main 原始碼版本不對等（訊息漂移），非程式碼缺陷；請平台以 main 最新版本重新建置、部署，再重驗 AC-021-01。

## 驗證
- cargo check --workspace --tests：通過（僅既有警告，無錯誤）。
- cargo test --workspace --no-fail-fast：全通過（無失敗）。

## 驗收條件（REQ-021，docs/acceptance/SA-078.md）
- AC-021-01：❌（待重驗）原始碼符合；部署版 @ 78bf1e5c 舊版訊息漂移，需重建部署後重驗。
- AC-021-02：⏭ 黑箱不可觸發（無外網故障注入權限），原始碼失敗輸出 `Error: failed to download startup files`，exit 1。
- AC-021-03：⏭ 黑箱不可觸發（同上），下載失敗重試 3 次後回報錯誤並非零退出。
- AC-021-04：✅ SHA256 與預期常數相符。

**純文件：** 是

**已合入：** PR #334 1f48aacc1d021a205dba0ce3c5929a9220a3b0e2（pr_merge.py）
